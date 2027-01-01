# RDP server: remote desktop for headless boards

Status: proposed 2026-10-08; tier 0 done; for tier 1 a test program works on Linux, nothing has run in VibeOS (2026-12-31). Step 1 may start; owner: rustconv-speedrun. Later steps: no owner. Roadmap: `docs/product/vibeos-roadmap.md`, quest 10g.

The Pi 4, the Pi 5 and Graviton usually run with no monitor, and the remote-desktop
client every Windows machine already has is `mstsc`. So VibeOS should *serve* RDP.
This doc says what RDP is, what the tree already has, and the order to build it in.
The protocol engine will be **IronRDP**.

## What RDP is

Microsoft's Remote Desktop Protocol, TCP (and optionally UDP) port 3389. Unlike VNC it is
not a pixel scrape: the server sends drawing orders and compressed bitmaps (newer servers
use H.264 or RemoteFX/progressive codecs through the graphics pipeline, `MS-RDPEGFX`), and
the client sends keyboard and mouse back. The layers, bottom up:

| Layer | What it does | Spec |
|---|---|---|
| X.224 / T.125 MCS | connection and channel framing, inherited from ITU conferencing | `MS-RDPBCGR` |
| TLS + CredSSP (NLA) | encryption; NLA authenticates the user (NTLM or Kerberos via SSPI) *before* a session is built | `MS-CSSP` |
| Capability exchange | screen size, colour depth, codecs, input types | `MS-RDPBCGR` |
| Fast-path I/O | screen updates out, input in | `MS-RDPBCGR` |
| Virtual channels | clipboard, drives, audio, printers, USB, display resize | `MS-RDPECLIP`, `MS-RDPEFS`, `MS-RDPEA`, ... |

On Windows the server side is a subsystem, not a program: TermService (`termsrv.dll`),
a remote display driver, remote keyboard/mouse drivers (`termdd`), and real multi-session,
where each session (1, 2, ...) has its own win32k session space, csrss and winlogon.

## What the tree has

- **A client.** `base/applications/mstsc` is rdesktop's engine (`vendor/rdesktop`) behind
  ReactOS's front end, so VibeOS already connects *to* RDP servers.
- **No server.** No TermService; `wtsapi32` is stubs; nothing is multi-session.
- **No NTLM through SSPI.** secur32's NTLM is Wine's, which leaves the work to a helper program from Samba that we don't have
  (roadmap, "NTLM doesn't work through SSPI").
- **Pieces that help.** Kernel TCP listen with a backlog (netstack `tditrans.rs`); a
  network-login service to imitate (`telnetd`); `schannel` is built on mbedTLS.

## Why IronRDP

[IronRDP](https://github.com/Devolutions/IronRDP) (Devolutions, MIT/Apache-2.0) is a Rust
RDP implementation split into crates: `ironrdp-pdu` (encoding), `ironrdp-connector` /
`ironrdp-acceptor` (state machines), `ironrdp-graphics` (codecs), channel crates
(clipboard, drives, audio, display control), and `ironrdp-server`, a ready server whose
embedder supplies a display source and an input sink. That embedder shape is exactly
tier 1 below, and it is Rust, which is the project's goal. FreeRDP's server library (C)
is the fallback.

It needs Rust `std` and **tokio** in guest user mode. The user approved `std` in the guest on 2026-12-25, and both work since
2026-12-28: `tools/payloads/ruststd` tests std, and `tools/payloads/tokioecho` tests tokio (timers, TCP with one
and with 50 connections, cancelling, refused connections, UDP, name lookup). Runs are in the roadmap, 10g.

**Decision: `ironrdp-server` as it is**, version 0.15.0 (December 2026), in a program of its own. It has one trait for the screen,
one for input and one for checking a logon, and it encodes the pictures itself. Its parts alone (`ironrdp-acceptor`, `-pdu`,
`-graphics`) would leave the session loop to us and still bring most of the dependencies. It changes often
(0.11 in June 2026, 0.15 in December), so the version is pinned.

### Tried on Linux (2026-12-31)

A small server of about 130 lines, against IronRDP's example client `screenshot`. **None of this ran in VibeOS.**

| Test | Result |
|---|---|
| TLS, right and wrong password | picture arrives; refused |
| NLA with an account given to the program, right and wrong password | picture arrives; refused with STATUS_LOGON_FAILURE |
| Built for the guest with Rust 1.100.1 | amd64 11.8 MB, arm64 10.0 MB |

Not tried: capture through GDI (it only compiles), input, and `mstsc` as the client.

### Dependencies

- **C code.** The default features bring aws-lc and zstd, so they stay off. One C library is left: zlib, through `winscard`, which
  `sspi` needs. With `flate2`'s Rust backend there (one word in winscard's Cargo.toml, so a `[patch]`) the program builds without a C
  compiler, and TLS and NLA still work.
- **Licences**, read from each crate's Cargo.toml: about 260 crates, nearly all MIT and/or Apache-2.0, some Unicode-3.0, ISC and
  BSD-3-Clause; no GPL, LGPL or MPL. `cryptoki`, `cryptoki-sys`, `flagset` and `sync_wrapper` are Apache-2.0 only, so this code is not
  linked into a DLL with GPL-2.0-only code. Their licence texts ship with the program.
- **Cryptography for TLS:** RustCrypto, through `rustls-rustcrypto` 0.1.0-pre.0, as in the test (decided 2026-12-31, conditions under Tiers).
  It is Rust only and needs no processor instruction that the Pi 4 lacks (not run in VibeOS yet). It is a pre-release, and its README advises against production use. The other
  candidates need C or assembler, or processor instructions the Pi 4 lacks; our schannel can't act as a server.

### Traffic

Measured with the same program: 1280x800 pictures made from VibeOS screenshots, one change per second, counted on the TLS connection.

| Change | Client without RemoteFX | Client with RemoteFX |
|---|---|---|
| First picture, empty desktop | 267 KB | 39 KB |
| Nothing | 0 | 0 |
| One character typed | 1.1 KB | 0.7 KB |
| A 322x516 window with text opens | 113 KB | 65 KB |
| Text in it scrolls by a line | 99 KB | 59 KB |
| It is dragged by 20 pixels | 93 KB | 55 KB |
| A photo-like area of 640x480 changes | 988 KB | 135 KB |

Which of the two `mstsc` gets is not checked.

**Required: connections that programs in VibeOS accept need larger buffers.** They have 2 KB each way now, so at most 2 KB per round trip
(roadmap, "Connections that programs in vibeos accept have 2 KB buffers", owner rpi-bringup). Computed from the table for ten drag
steps a second, which need 550 to 930 KB/s:

| Round trip | 2 KB buffer | 64 KB buffer |
|---|---|---|
| 1 ms (cable at home) | 2,000 KB/s: enough | not the limit |
| 5 ms (Wi-Fi, for example) | 400 KB/s: typing is fine, dragging and scrolling lag | 12,800 KB/s |
| 50 ms (from outside) | 40 KB/s: the first picture takes 1 to 7 s, one drag step 1.4 to 2.3 s | 1,280 KB/s: enough |

So the first steps work at home with 2 KB; 64 KB is the goal before the server is used over Wi-Fi or from outside.
**Order:** first rustconv-speedrun's change to how afd resizes a socket's buffers, then the larger buffers.

## Tiers

**0. A display with no monitor.** win32k needs a surface. A headless Pi may get no GOP
framebuffer, and Graviton has no GPU at all. Add a memory-backed display (a miniport whose
"framebuffer" is RAM at a configured mode), selected when firmware hands over no GOP. It is
needed by any remote display, RDP or VNC.
*Done:* when the firmware hands over no framebuffer, sysfb falls back to a 1024x768, 32-bit frame in
non-paged pool that nothing scans out (`sysfb-rust/src/sysfb.rs`, `SysFbHeadless`). The mode is fixed.

**1. Shadow the console over RDP.** A service (`rdpsvc`) that:
- listens on 3389 and runs the IronRDP acceptor;
- captures the console with `BitBlt` from a display DC (start with periodic full-frame comparison; a list of
  changed areas from win32k later);
- encodes bitmap updates (`ironrdp-server` does it: compressed bitmaps, or RemoteFX if the client offers it);
- injects input with `SendInput` on `WinSta0\Default`, following desktop switches to the
  Winlogon desktop.

Hard parts:
- **Ctrl+Alt+Del**: tier 1 needs `SendSAS` for the service, and winlogon takes the sequence from win32k.
- **Desktop switching**: the service must reattach when the input desktop changes. There is no event for it yet, so it polls
  `OpenInputDesktop`. The rights are there: winlogon gives SYSTEM full access to WinSta0 and to the Winlogon desktop
  (`winlogon-rust/src/security.rs`; read, not run).
- **Security**: start with TLS-only security and let the user log in at winlogon's screen
  (mstsc warns, then connects). NLA needs NTLM in secur32 first (roadmap, "NTLM doesn't work through SSPI"):
  IronRDP can check accounts through the system's Negotiate package, or against passwords given to the program, which is
  no use for the accounts in SAM. Owed, not skipped: a box reachable on 3389 without NLA is exposed to anyone who can
  reach the login screen.

Order (new on 2026-12-31: a picture first, because it needs neither input nor Ctrl+Alt+Del):

1. **A picture.** Payload `rdpsrv`: the test program in the Startup folder, TLS, input ignored. The harness forwards a port as for
   `httpd`, and the example client on the host saves a PNG. It listens only when this payload is chosen, never by
   default, and its test account exists only in the test image. *Done when* the PNG has the desktop's size and matches a QEMU screenshot
   taken at the same time (95% of the pixels), and a wrong password is refused, on amd64 and arm64. It also shows whether tokio-rustls
   and capture through GDI work in the guest, and how fast.
2. **Input, and `mstsc` as the client**, still as a payload: keys and mouse through `SendInput`. `mstsc` is what people will use, so it is tested here
   at the latest. *Done when* text typed in `mstsc` appears in Notepad.
3. **Ctrl+Alt+Del**: the SAS work and `SendSAS`, before the service, so `rdpsvc` never depends on an injected key combination.
4. **The service `rdpsvc`**, as SYSTEM: off by default, TLS from its first version, with an ECDSA P-256 key and a certificate of its own, made at first start and readable
   only by SYSTEM. On the Pi 4 and Pi 5 that waits until their hardware random generator feeds the seed (roadmap, "The Pi's hardware random
   generator isn't used"); it polls for desktop switches and compares full frames. The user logs on at winlogon's screen. For the home network only
   until step 5.
5. **NLA**, after NTLM works in secur32. Needed before the service is recommended outside the home network.
6. Later: a desktop-switch event, changed areas from win32k, other screen sizes, a separate mouse pointer.

Tier 1 needs no session space: it shadows session 0's console.

**Decided by the user (2026-12-31):**
- Logging on at winlogon's own screen over TLS is fine as a start; NLA comes later (step 5). Until then the service stays off by default and
  is for the home network only (limits set by control-plane).
- Step 1 may start now; it doesn't wait for the work replacing outside C libraries.

- The service uses RustCrypto (`rustls-rustcrypto`) for TLS, on the home network, under these conditions:
  - the exact version is pinned, and one function chooses the provider, so that changing it stays a one-line change;
  - the service's key is ECDSA P-256; no RSA key;
  - only TLS 1.2 and 1.3;
  - the service is off by default;
  - before it can be reached from the internet, the choice of cryptography is decided again.

  This covers the remote desktop server only, not schannel ([`vendored-c-to-rust-crates-plan.md`](vendored-c-to-rust-crates-plan.md), P3).

This tier is the deliverable: the Pis and Graviton reachable from any Windows machine.

**2. Real Terminal Services (multi-session).** Per-session win32k and session space, csrss
and winlogon per session, a display driver per session. Deep kernel and win32k work that
ReactOS never finished. Only if "several users on one box" becomes a goal.

**3. Channels and codecs.** Clipboard and display resize first, then drive redirection and
audio, then H.264 (the Pi 5 has no hardware encoder: a CPU cost).

## Verification

- QEMU: a host-side IronRDP or FreeRDP client in `tests/qemu` connects through a slirp
  hostfwd to 3389, logs in, and checks a frame for the desktop marker. No `mstsc` needed
  in CI.
- Boards: `mstsc` from the Windows host to the Pi's lease address.
