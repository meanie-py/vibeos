# GPU acceleration: lavapipe, then venus, then DXVK — design

**Status:** SCOPING, 2026-12-12. Owner: unassigned. Roadmap: Phase 1 item 5
(`docs/product/vibeos-roadmap.md` "Phase 1"), §12c for real GPUs, and the Known bug
"Windowed Chrome needs DirectComposition and a WARP D3D11 device".

**Summary.** No process in the guest can get a working Direct3D 10/11/12 device today. The
system OpenGL is Mesa 2.6 (GL 1.1), so wined3d falls back to its no-3D adapter, and there is
no `vulkan-1.dll` anywhere in the image. Yet four in-tree consumers already `LoadLibrary`
it, and the paid Rust wined3d carries a complete Vulkan renderer that has never run. GPU
phase 1 (the user's decision, 2026-12-12) therefore needs only two new binaries: a Vulkan
loader and Mesa's lavapipe, built out of band the way softpipe already is. Add a real DComp,
and Chrome's compositor and D3D12 (via vkd3d) both open up. Phase 2 swaps the CPU for the
host GPU through virtio-gpu and Mesa venus, using a render-only Rust driver rather than WDDM.
Phase 3 (DXVK) collides with the Rust goal and is put to the user as a question.

Measured below means read from the tree at `a8c07cc12c5`, from the cached Mesa 26.2.4
source/build under `~/.cache/vibeos-mesa/31e0d6330ff3c25a/`, or from the host's QEMU
binaries. *Inferred* is marked.

---

## 1. Today's graphics stack, end to end (measured)

**Kernel display path: XDDM only, and the minimal version of it.**
- `sysfb.sys` (`drivers/video/sysfb`, Rust in `sysfb-rust`) is the only display driver on
  every arch. It is a legacy boot-start driver that drives the firmware's GOP or ramfb linear
  framebuffer and creates `\Device\Video0` by name. `docs/engineering/sysfb-pnp-design.md`
  makes it a PnP BasicDisplay equivalent (steps 0-4 done).
- `framebuf.dll` (`win32ss/drivers/displays/framebuf`, Rust in `framebuf-rust`) is the GDI
  display DLL that win32k loads on top of it.
- **`videoprt.sys` is gone.** It left the build in `946a0d1a7ba` (2026-10-11) with every
  VGA/VBE/bochs/vmware miniport. `win32ss/drivers/miniport/CMakeLists.txt` is now empty. An
  XDDM vendor miniport (the §12c rung 1 plan) would need videoprt back. Its Haiku translation
  is parked at `~/vibeos-rust-staging/parked/videoprt-rust`.
- DirectDraw-era kernel pieces exist (`win32ss/reactx`: `dxg.sys`, `dxapi.sys` in Rust,
  `dxgthk`) but nothing drives them.
- **dxgkrnl/WDDM is missing.** `win32k-rust/src/d3dkmt.rs` has the `NtGdiDdDDI*` syscall
  surface over an empty `REACTOS_WIN32K_DXGKRNL_INTERFACE`, so every adapter call returns
  `STATUS_PROCEDURE_NOT_FOUND`.
- QEMU display: x86 smoke uses `-vga std`, arm64 uses `ramfb` (`qemu/start.sh`). No
  virtio-gpu device is attached anywhere.

**OpenGL.**
- `opengl32.dll` is all Rust (`opengl32-rust`, flipped 2026-10-10).
- Its ICD discovery (`icdload.c`/`.rs`) first reads a per-user override key. It then asks the
  display driver through `ExtEscape(OPENGL_GETINFO)` and looks the answer up under
  `HKLM\...\OpenGLDrivers`. framebuf answers no escape, so the built-in software
  implementation is used: `swimpl` over `vendor/mesa`, which is **Mesa 2.6, GL 1.1, frozen on
  purpose** (`dll/opengl/Mesa_for_ReactOS.txt`, CORE-7499).
- **Correction to the brief: wined3d does NOT render through softpipe in the OS.**
  softpipe (Mesa 26.2.4, `tools/mesa/build-mesa.sh`) is a TEST dependency. It is built out of
  band, pinned by sha256 and staged app-local by modrun (`bin\modrun\gl\opengl32.dll` +
  `libgallium_wgl.dll`, 18.6 MB on amd64). "Nothing in the OS image changes" (script header).
  In the shipped OS, wined3d sees GL 1.1, refuses it (no GLSL), and drops to `renderer=no3d`.
  The roadmap's Mesa entries are about that test path: the OOM loading the 18 MB DLL at 512M,
  and softpipe's ~200M of tile caches per context in `known-bugs-closed.md`.

**Direct3D (Wine, almost all of it Rust now).**
- d3d8, d3d9, ddraw, d3d10/10_1/10core, d3d11 (`b619f803169`, 2026-12-06), dxgi (2026-12-08),
  wined3d as `d3dwine.dll` (2026-11-08, 29 TUs, $6.42) and dcomp are all flipped to Rust
  cells.
- wined3d's Vulkan renderer (`adapter_vk`, `context_vk`, `texture_vk`, `shader_spirv`) is
  18,464 lines of that Rust. Its modrun grading ran on GL (softpipe) and no3d only. With no
  `vulkan-1.dll` in any image or payload, the Vulkan half has **never executed**. That is
  inferred from the absence; there is no log that shows it.
- The renderer is chosen from `HKCU\Software\Wine\Direct3D\renderer` or
  `WINE_D3D_CONFIG=renderer=vulkan` (`wined3d_main.c:327,347`). AUTO means OpenGL.
- d3d11 maps `D3D_DRIVER_TYPE_WARP` to "hardware" with a FIXME (`d3d11_main.c:200`), so
  WARP works exactly when adapter 0 does.

**vkd3d and d3d12.**
- `vendor/vkd3d` is version 2.2: `libs/vkd3d` 28K lines, `vkd3d-shader` 96K. It builds as a
  static lib that `d3dwine_shims` links, so wined3d gets its DXBC-to-SPIR-V compiler from it.
- `d3d12`, `d3d12core` and `dxcore` are built only under
  `if(DLL_EXPORT_VERSION GREATER_EQUAL 0xA00)` (`dll/directx/wine/CMakeLists.txt`).
- `DLL_EXPORT_VERSION` defaults to `0x502` (`sdk/cmake/config.cmake:70`), and all three
  `build-*/CMakeCache.txt` in this worktree have 0x502. So **d3d12.dll is not compiled.**
- d3d12 itself is small: `d3d12_main.c` is 417 lines, and d3d12core is two spec stubs.

**Vulkan: no loader, no ICD.** No `vulkan-1`/`winevulkan` target exists in the tree. Only
headers (`sdk/include/wine/vulkan.h`, `vendor/vkd3d/include/vulkan`). Four consumers already
look for one:

| Consumer | Site |
|---|---|
| wined3d Vulkan adapter | `adapter_vk.c:96` (Rust: `adapter_vk.rs:2525`): `winevulkan.dll`, then `vulkan-1.dll` |
| d3d12 | `d3d12_main.c:45` |
| dxgi's D3D12 swapchain | `dxgi/swapchain.c:3160` (+ `vkCreateWin32SurfaceKHR`) |
| vkd3d | `libs/vkd3d/device.c:492`, `SONAME_LIBVULKAN "vulkan-1.dll"` (`config.h`) |

**DirectComposition.**
- `dll/win32/dcomp/device.c` is Wine's 55-line stub. All four entry points return E_NOTIMPL.
- `IDXGIFactory2::CreateSwapChainForComposition` is also a stub (`dxgi/factory.c:390`).
- `tools/payloads/chrome/compprobe.cpp` replays Chrome's sequence. On
  `20261212-005142-W2cWTE-smoke-amd64` it failed at step one: `D3D11CreateDevice` returned
  E_FAIL for every driver type.

**virtio.**
- `vendor/virtio` (virtio-win's PCI transport) serves netkvm and the input driver.
- `vioblk.sys` is a Rust-native virtio-blk miniport on the `virtio-drivers` 0.13 crate.
- That crate's `device/gpu` module is **2D only**: GET_DISPLAY_INFO/EDID,
  RESOURCE_CREATE_2D, SET_SCANOUT, TRANSFER_TO_HOST_2D, FLUSH and cursor. It has no
  contexts, SUBMIT_3D or blobs.
- No virtio-gpu driver of any kind is in the tree.

---

## 2. GPU phase 0: a measurement before any build work ($0, about a day)

Chrome for Testing 157 is already cached at `~/.cache/vibeos/vendor/chrome-157.0.8103.38/`.
It ships a Khronos loader (`vulkan-1.dll`, PE32+, 988 KB) and SwiftShader
(`vk_swiftshader.dll`, 5.4 MB). SwiftShader imports only GDI32/KERNEL32/USER32. The loader
imports ADVAPI32 and nine CFGMGR32 functions (`CM_Get_Device_ID_ListW`,
`CM_Open_DevNode_Key`, ...; `dll/win32/cfgmgr32` exists). It reads
`SOFTWARE\Khronos\Vulkan\Drivers` and probes `D3DKMTEnumAdapters2`/`D3DKMTQueryAdapterInfo`.

The run: stage both app-local beside the d3dwinetest/compprobe exes on amd64, register the
ICD with `hive_inf`, and set `WINE_D3D_CONFIG=renderer=vulkan`. That answers three things
before anyone cross-builds LLVM:
1. Does a stock loader enumerate an ICD on our cfgmgr32/registry/D3DKMT surface?
2. Does the Rust wined3d Vulkan renderer come up?
3. How far does compprobe get?

This is amd64-only (Chrome ships win64). SwiftShader is a probe here, not the product (§7 Q2).

---

## 3. GPU phase 1: lavapipe + a Vulkan loader on the CPU

### What must be built

**(a) lavapipe, out of band.** Extend `tools/mesa/build-mesa.sh`, or add a sibling
`build-lavapipe.sh` under the same pin/cache/`pecheck` discipline, with
`-Dvulkan-drivers=swrast`.
- **lavapipe requires LLVM** (measured, Mesa 26.2.4 `meson.build:321`: "Lavapipe Vulkan driver
  requires LLVM"; `:2019` also needs LLVM draw).
- So the real new work is **cross-building LLVM** as static libraries for
  `{i686,x86_64,aarch64}-w64-mingw32` (msvcrt flavour, like softpipe). Mesa's meson then has
  to find it through a cross `llvm-config` or cmake. *Inferred* cost: one to two hours per
  arch, cached by key. *Inferred* DLL size: several times softpipe's 18 MB.
- lavapipe advertises Vulkan 1.4 when LLVM ≥ 10 (`lvp_device.c:70`).
- Its Windows WSI is usable as is. lavapipe initialises with `.sw_device = true`
  (`lvp_wsi.c:45`), so `wsi_common_win32.cpp` takes its GDI path (`CreateDIBSection` +
  `StretchBlt`, `:574`, `:831`). The DXGI/DComp/D3D12 path (`:188`, `:402`) is only for
  non-sw devices with a D3D12 queue. **Presenting needs nothing beyond GDI and framebuf.**
- The same LLVM build also yields **llvmpipe** (GL 4.5) for free. That gives a much faster
  replacement for softpipe in modrun, and an option for a real system GL later (§7 Q5).

**(b) `vulkan-1.dll`.** Two routes:
- *1a (unblocks now):* the Khronos Vulkan-Loader (C, Apache-2.0), cross-built out of band the
  same way, for all three arches.
- *1b (the Rust answer):* an in-tree `vulkan-1` cargo cell **written** in Rust, not
  translated. It only needs to cover ICDs, with no layers at first. Its job is the ICD
  manifest scan of `HKLM\SOFTWARE\Khronos\Vulkan\Drivers`, `vk_icdNegotiateLoaderICDInterfaceVersion`,
  dispatchable-handle trampolines and the instance/device dispatch tables. Grade it against
  the Khronos loader with `difftest-contract`, using the same ICD and a call script. The
  size is *inferred* to be a few thousand lines of Rust. Who builds which route is §7 Q1.

**(c) DComp + composition swapchains (fresh Rust; Wine has no code to translate).**
- `DCompositionCreateDevice{,2,3}`, `CreateTargetForHwnd`, `CreateVisual`, `SetContent`,
  `SetRoot` and `Commit` in `dcomp-rust`.
- `CreateSwapChainForComposition` in `dxgi-rust`, as a wined3d swapchain whose present target
  is the HWND bound by the DComp target. `Commit`/`Present1` blit to it.
- That is exactly the sequence compprobe checks, pixel readback included. The roadmap entry
  already ties this DComp to the lavapipe decision.

**(d) d3d12.** Build `d3d12`/`d3d12core`/`dxcore` at every `DLL_EXPORT_VERSION`. This
follows the precedent of `30a010d6851` (2026-10-17), which did the same for the d3d10/11
family "because Chrome, Office and Media Foundation import d3d11/dxgi". d3d12's imports
(dxgi, d3dwine, kernel32_vista, ucrtbase, ...) are all already built at 0x502. Raising
`DLL_EXPORT_VERSION` globally is the alternative and changes every DLL's exports (§7 Q3).
`d3d12_main.c` (417 lines) and dxcore (28) are a negligible Haiku translation. vkd3d stays
vendored until its planned translation, but shipping d3d12 turns its `libs/vkd3d` D3D12
runtime (28K lines, linked but unreachable today) into live code. That raises the priority
of the roadmap's "translate where none exists: ... vkd3d".

### Rust implications
- Mesa (lavapipe 22K + llvmpipe 45K + gallivm 54K + NIR 153K + vulkan runtime 59K lines,
  measured) and LLVM are not translation targets. They are a driver we host, like FEX ("an
  emulator we drive"). They stay out of band, so nothing enters `vendor.yaml`.
- If either ever moves in-tree, it needs a `vendor.yaml` entry (`vibeos-cli check` gates it).
- Everything this phase writes is Rust: the loader (1b), DComp, the composition swapchain,
  and probes.
- It also *activates* paid Rust: the 18K-line Vulkan half of wined3d.

### Risks specific to phase 1 (*inferred* unless stated)
- **JIT on our MM and SEH.**
  - gallivm JITs every shader and draw path, so it needs executable, writable mappings.
  - JIT frames have no `RUNTIME_FUNCTION`, so on amd64/arm64 a fault or a stack walk through
    one meets our unwinder on unregistered code. Mesa's code doesn't throw, but our
    dispatcher must not wedge.
  - Chrome's GPU process mitigations (ACG/dynamic-code) would forbid JIT entirely. Use
    `tools/payloads/chrome/acgprobe.c` to check the actual policy, not assume it.
- **LLVM on aarch64-windows.** MCJIT COFF/AArch64 relocations are less exercised than
  x86_64. Pin `-march=armv8-a` as softpipe does: QEMU runs cortex-a72.
- **i386 address space.** A large LLVM image plus JIT inside 2 GB. The 2026-11-21 heap
  address-space leak fix matters here.
- **Memory.** modrun already needs 1.5G for softpipe. Expect similar or more.
- **Speed under TCG.** softpipe `gl` cases take about 2 min per process. lavapipe should be
  faster per pixel, but LLVM compile time per pipeline is paid under emulation. Chrome's path
  is copy-only (Map/CopySubresourceRegion/Present1), so it is cheap.
- **App-local beats system32.** Chrome's own `vulkan-1.dll` in its exe directory wins the
  search order. That is harmless: it is a stock Khronos loader and reads the same `Drivers`
  key. The SwiftShader `.json` beside it is not registered, so it is not picked up.

### Test plan
1. **`vkprobe`** (new, `tools/payloads/`) on all three arches:
   - instance and physical-device enumeration (prints `deviceName`, `apiVersion`);
   - device creation, clear and readback hash;
   - a `VK_KHR_win32_surface` swapchain presented to a window and read back through GDI.

   Optionally, `vulkaninfo --summary` built from Vulkan-Tools.
2. **d3dwinetest** (d3d11, dxgi, d2d1, dwrite) with `renderer=vulkan`.
   - Baseline (2026-10-17, compat roadmap): d3d11 has 213 skipped and 0 failures because no
     device exists; dxgi has 83 tests and 0 failures; d2d1 has 166 tests and 0 failures.
   - Success means skips turn into executed tests. Judge failures against Wine's own
     `todo_wine` on lavapipe, not against zero.
3. **modrun `device` cases** for d3d8, d3d9, ddraw and dxgi with `renderer=vulkan`.
   - Each pairs the C oracle (`d3dwine_c`) with the Rust wined3d, as the GL cases do.
   - This is the first grading of the Vulkan backend's Rust.
   - Wine's d3d8/d3d9 FFP-on-Vulkan goes through `ffp_hlsl` (present in tree). Its coverage
     is unmeasured.
4. **d3d12**: import Wine's `d3d12` winetest at the DLLs' sync point (wine-10.1-dev
   `b00c7619f1b`). Today the tree has winetests for d3d11/dxgi/d2d1/d3dcompiler_43/opengl32
   only; d3d8/d3d9 are not imported, and d3drm/d3dx9_36 are disabled "OpenGL 2.0+ Required".
5. **Chrome**: compprobe PASS, then rung 3 *without* `--disable-direct-composition`.
6. Smoke ×3 must stay green. Nothing here is on the boot path until lavapipe ships in the
   image.

### Exit criteria
- vkprobe green on i386, amd64 and arm64.
- d3d11, dxgi and d3d12 suites run devices on all three, with failures itemised against Wine.
- modrun Vulkan `device` cases are byte-identical C-vs-Rust.
- compprobe PASS on amd64.
- The Known bug entry closes, and the roadmap's rung 3 flag is dropped.

**Cost.** $0 paid translation, apart from d3d12/dxcore, which is cents on Haiku. Compute is
the LLVM cross-build, cached. Engineering: **M** for lavapipe + loader 1a + d3d12, **M** for
DComp + the composition swapchain, **S-M** for loader 1b.

---

## 4. GPU phase 2: virtio-gpu + Mesa venus in QEMU

Venus serialises Vulkan calls into a virtio-gpu context. The host's virglrenderer replays
them on the host's Vulkan driver.

### WDDM vs XDDM: neither, for now
- The open-source Windows virtio-gpu drivers (virtio-win `viogpudo`, the 3D `viogpu3d`) are
  WDDM, so they need the dxgkrnl that §12c has yet to build. XDDM (a miniport under the
  videoprt we just removed, plus a display DLL) has no model for user-mode command
  submission at all.
- Proposal: a **render-only Rust kernel driver** in the role of a Linux render node.
  - Built on the `vioblk` precedent: `virtio-drivers` transport and a cargo cell, bound to
    `PCI\VEN_1AF4&DEV_1050`.
  - Exposes `\Device\VirtioGpu0` with `DeviceIoControl` calls that mirror the seven DRM
    ioctls venus actually uses (measured, `vn_renderer_virtgpu.c`): `GETPARAM`, `GET_CAPS`,
    `CONTEXT_INIT`, `RESOURCE_CREATE_BLOB`, `RESOURCE_INFO`, `MAP`, `EXECBUFFER`.
  - A context is a file object, so it dies with its process.
- Scanout stays sysfb+framebuf on a separate display: `-vga std`/ramfb, or virtio-vga's VGA
  window. Venus images are presented by lavapipe's same sw WSI path (CPU copy, GDI blit).
  With no D3D12 queue, `wsi_common_win32.cpp:402` picks sw.
- When §12c lands dxgkrnl, this driver is replaced by a WDDM one. The ioctl layer is the
  seam.

### What must be built
1. **The KMD (fresh Rust).** On top of virtio-drivers' 2D module:
   - capsets (`GET_CAPSET_INFO`/`GET_CAPSET`; the venus capset);
   - `CTX_CREATE` with context_init;
   - `SUBMIT_3D` with fences and ring indices;
   - `RESOURCE_CREATE_BLOB`, `MAP_BLOB`/`UNMAP_BLOB`;
   - mapping the host-visible memory BAR (`hostmem`) into user processes (MDL and section
     mapping; whether our MM can do write-combined user mappings of a BAR is a check, not a
     given);
   - MSI-X via `IoConnectInterruptEx`, which vioblk already uses.

   Either upstream virtio-drivers' 3D support or carry it in our crate.
2. **A venus renderer backend for Windows**: `vn_renderer_win.c`, modelled on
   `vn_renderer_virtgpu.c` (1,282 lines; it includes `xf86drm.h`, `sys/mman.h` and
   `virtgpu_drm.h`, so it cannot compile for Windows as is). Venus also has
   `vn_renderer_sim_syncobj.c`, which spares the kernel a syncobj API.
   - This is a patch to Mesa, carried in the out-of-band build script as softpipe's
     `vtn_private.h` sed is, and offered upstream.
   - Venus's `_WIN32` handling today is two `#ifndef VK_USE_PLATFORM_WIN32_KHR` guards
     (`vn_instance.c:59`, `vn_physical_device.c:1148`). It is a C patch to foreign code; there
     is no Rust angle.
3. **The QEMU host side.**
   - The default `windows-host` QEMU (11.0.50) lists `venus`, `blob` and `hostmem` on
     `virtio-gpu-gl-pci` (measured). That proves only that QEMU compiled them.
     virglrenderer's venus server and its blob export are Linux-centric (*inferred*), so
     venus on a Windows host is unverified.
   - The `native` backend's QEMU 8.2.2 has neither property (measured).
   - So phase 2 needs a QEMU ≥ 9.2 (*inferred* first venus release) on a Linux host with a
     real Vulkan GPU. WSL's GPU is D3D12 behind `/dev/dxg`, so venus there would stack
     translations.
   - A CI-shaped harness is part of the work. The guest driver can be developed against
     2D/no-venus first.

### Test plan and exit
- The KMD gets a kmtest-style ioctl suite and a `vkprobe` run with `VK_ICD_FILENAMES`
  pointing at venus.
- Re-run phase 1's d3dwinetest, modrun Vulkan and compprobe sets on venus. They must match
  the lavapipe results; the lavapipe numbers are the oracle.
- Exit: vkprobe, d3d11/d3d12 suites and compprobe green on venus on amd64 and arm64, plus a
  frame-time number against lavapipe.
- **Cost:** L. $0 translation. The risk is concentrated in the host setup and the BAR mapping.

---

## 5. GPU phase 3: DXVK for D3D9-11

DXVK replaces Wine's d3d9/d3d10/d3d11/dxgi with C++ that targets Vulkan 1.3 directly.
lavapipe (1.4) and venus both meet its floor on paper.

**The collision.** Our d3d9, d3d11, dxgi and wined3d are paid, graded Rust. DXVK displacing
them is the "never hide a translation from the build" anti-pattern applied at the DLL level,
even if it is faster. DXVK is also C++ (zlib licence) and its releases target x86/x64
(arm64: *unverified*).

**Proposal (§7 Q4).** DXVK is not a replacement. It is either:
- (a) an **oracle**: run the same d3dwinetest/modrun cases on DXVK and on wined3d-Vulkan, and
  every divergence is a bug in one of them; or
- (b) an **opt-in app-local** drop-in for users who want speed.

The performance work then goes into the Rust wined3d's Vulkan path, which is now ours to
optimise.

**Exit for (a):** a diff report per Wine suite. **Cost:** S to stage, using the out-of-band
recipe pattern; ongoing triage.

## 6. Real GPUs

Out of scope here. See §12c and `modern-windows-compat-roadmap.md` "Boss 2": XDDM (which now
also needs videoprt back), then WDDM 1.1, then 2.x with dxgkrnl and a CDD-style adapter.
Phases 1 and 2 still help it:
- the Vulkan loader becomes the WDDM ICD path (it already probes `D3DKMTEnumAdapters2`);
- the D3D runtimes are already Vulkan-ready;
- the venus ioctl seam is where a WDDM virtio driver (`viogpu3d`) will plug in, and that
  driver is the doc's own suggested first dxgkrnl test.

---

## 7. Open questions for the user

1. **Loader:** ship the Khronos C loader out of band first (1a) and write the Rust one after,
   or go straight to Rust (1b)? Recommendation: 1a to unblock, 1b right behind it.
2. **SwiftShader vs lavapipe.** SwiftShader is already on disk for amd64 and is smaller. It is
   proposed only for phase 0, because lavapipe gives one ICD on all three arches and leads
   into venus (same Mesa). Confirm.
3. **d3d12 gating:** ungate d3d12/d3d12core/dxcore at 0x502 as `30a010d6851` did for
   d3d10/11 (recommended), or raise `DLL_EXPORT_VERSION` to 0xA00 tree-wide (a separate,
   much larger decision)?
4. **DXVK:** oracle/opt-in (recommended), replacement, or skip?
5. **Ship in the image?**
   - lavapipe in `system32` plus the `Khronos\Vulkan\Drivers` key would make D3D11 work for
     every app, Chrome included. The cost is ISO size and an LLVM JIT in every D3D process.
   - The alternative is to keep it payload-only until venus.
   - Related: replace the frozen Mesa 2.6 system GL with llvmpipe from the same build?
6. **Phase 2 host:** venus needs a Linux QEMU host with a real GPU. Which machine, and is a
   non-default smoke backend acceptable for this lane?
