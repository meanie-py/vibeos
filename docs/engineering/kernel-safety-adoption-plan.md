# Which safety families to adopt next

Status: DRAFT, 2026-12-19, for review by the user and the Codex lane. Read from origin/master
`af42ac4e654` and Codex's unlanded `adopt-*` branches. I have not built or run any of it.

Parent: roadmap Phase 1 item 1, Phase B. Design: `kernel-safety-design.md`.

## Recommendation

After the branches Codex has already written, do these in order:

1. **Checked user buffers**, starting in win32k.
2. **Checked sizes** for allocations and copies.
3. **Kernel handles.**
4. **Locked pages (MDLs) and process attach.**
5. **More of the families that already have tools**: object references and pool memory.

Families 1 and 2 come first because system calls handle user pointers and sizes everywhere, and any
program can reach that code.

## How this is ranked

Unsafe code count times how easily a program can reach it. Two adjustments:

- **The unsafe count is per crate, not per family.** `usbhub3-rust` has 3,936 counted sites and
  `portcls-rust` 2,671, but both sit behind a device. `win32k-rust` has 5,661 and is reached directly by
  system calls.
- **Volume alone does not decide.** The roadmap already rejects the raw unsafe count as a goal: measure
  the manual obligations that a type takes over.

| Family | Manual sites | Reach | Type today |
|---|---|---|---|
| User buffers | not countable by name, see below | direct, any program | partial |
| Sizes | not counted | direct, any program | none |
| Kernel handles (`ZwClose`) | 888 in 67 crates | indirect | none found |
| MDLs | 147 in 27 crates | sockets and file I/O | paging and USB transfer guards only |
| Process attach | 58 in 8 crates | direct in places | none found |
| Object references | 1,118 in 48 crates | direct | `ObRef`, with a codemod |
| Pool memory | 2,610 in 92 crates | direct and indirect | `PoolBox`, with a codemod |

Site counts are text matches on master, before Codex's unlanded branches. They are for comparison only,
and `adopt-site-report` should replace them.

## Already in flight: do not duplicate

On master, 2026-12-19: CPU statistics, handle references, pool temporaries, native locks, driver
requests, GDI objects, dispatcher waits, loader ownership.

Written and not landed, in stack order: counted names, guest arguments, pipe resources, push locks,
executive resources, USER callouts, boundary captures, LPC replies, APIC service, I/O counters, input
workers, UART startup, site report, keyed waits, pipe names, registry components. Codex's log shows
the first two gated. Pipe resources was running when I read it.

**These should land before a new family starts.** Several touch the same files.

## Family 1: checked user buffers

**The problem.** A pointer from a program is an ordinary raw pointer in our code. Nothing stops a
function from reading it directly. win32k-rust has its own copy helpers (`capture_from_user`,
`publish_to_user`) beside the shared ones (`probe_read_user`, `read_back`), and using any of them is
optional.

**The lint needs more sources.** `raw_user_access` looks for pointers that arrive as `Nt*` arguments.
A user pointer can reach the kernel in other ways, and can cross a crate before it is used. Teach the
lint every source first, because it supplies the work list.

**The types:**

| Type | Holds | Allows |
|---|---|---|
| `UserPtr<T>` | an address from user mode | `read()` and `write()`, which check the range, copy under the fault guard and return an error. No way to borrow |
| `UserSlice<T>` | address and element count, with the byte size checked when built | copy in, copy out, zero, `to_kernel()`. No method takes a length |
| `CallbackReply` | the reply address **and** length from `KeUserModeCallback` | `copy<T>()`, which rejects a short reply, and `copy_into(&mut [u8])`, which never copies more than the buffer |

`T` must be a plain type that is valid for any bytes. Pointers inside a copied struct stay `UserPtr`.

Five rules the types should enforce:

1. **Copy once, then use only the copy.** Reading twice lets a program change the value in between.
2. **Every address from user mode gets the same check**, however it reached the kernel.
3. **Kernel-mode callers use a different constructor**, so skipping the check is visible in review.
4. **A buffer carries its own length.** The length that was checked is the only length a copy can use.
   No method takes a second one.
5. **Copy counts once, then validate the copy.** When a list of counts sizes a second buffer, the sum and
   the code that uses the list must both use the kernel copy. `UserSlice::to_kernel()` returns the copy,
   and validation takes that type.

**Order of work:**

1. `CallbackReply`. It has few call sites, so it is a good pilot. Codex's `adopt-user-callouts` changes
   the locking around the same code, not the reads.
2. The sites the extended lint reports.
3. Structures with a size in their header, together with family 2.
4. The remaining win32k `Nt*` functions, then replace win32k's own helpers with the shared types.

**Done when** no `Nt*` function in win32k takes a raw user pointer past its first lines, and the fixed
lint has an empty baseline.

**Coordination.** Ordinary bug fixes do not wait for this family. Land `adopt-user-callouts` first or
agree on an order: both edit `callback.rs`.

## Family 2: checked sizes

**The problem.** Size arithmetic uses plain integers. The C's `sizeof` makes a product 64-bit on 64-bit
kernels, and a port can lose that by multiplying in `u32`. Nothing in the type shows whether a size was
checked.

**The type.** `ByteLen`, built only by checked operations: `ByteLen::array::<T>(count)?`,
`.add(header)?`. `PoolBuffer` and `UserSlice` accept a `ByteLen` and not a plain integer.

**Order of work:** win32k allocations whose size contains a multiply; then ioctl handlers in afd, ks and
the file systems. A lint can list allocations that multiply in `u32`.

**Proof:** Kani on the arithmetic, over full-range inputs.

## Family 3: kernel handles

888 manual closes, most in pnpmgr (190), iomgr (99), win32k (71) and config (39). I found no owning type.
`OwnedHandle` closes on drop, with `into_raw()` for handing one over. Two details matter:

- It must record whether the handle is a kernel handle. Closing a user handle from the kernel can
  close something the program swapped in.
- A close must run in the process that owns the handle, so a guard must not outlive a process attach.

This is a good fit for the existing codemod approach, because most uses open and close in one function.

## Family 4: locked pages and process attach

- **MDL guard.** Unlock and free in the right order on every path, with the lock state in the type.
  147 sites; afd (22), classpnp (17) and fastfat (16) lead. Codex already has an MDL owner in
  `usbport-rust/src/urb_mdl.rs` and partial-MDL checks in NDIS, so extend those.
- **Attach guard.** Detach on every return. 58 sites, 25 in ntoskrnl and 15 in win32k. User pointers
  belong to one address space, so a `UserPtr` read inside an attach needs the guard as evidence.

## Family 5: more of what exists

Object references and pool memory already have types and codemods. Run them crate by crate, ordered by
reach: lpc-rust (169 object sites), iomgr-rust (173), win32k-rust (125 object, 436 pool), se-rust (73).
Sites the codemod refuses go to review, as roadmap Phase B describes.

## Not yet

- **User-mode code.** The counts are far larger: about 6,950 COM releases, 6,700 heap frees and 2,500
  registry key closes. A bug there usually harms one process, and it needs its own library. It is a
  separate roadmap item.
- **MM core.** Stays out of mechanical migration, as already decided.
- **usbhub3 and portcls.** High counts, lower reach. The families above will cover much of them.

## Evidence for each family

The four kinds already required: misuse tests that fail to compile, Miri under both models, a bounded
proof, and a real caller through the three-architecture gate. Two additions for families 1 and 2:

- **A guest test per bug class** that passes bad addresses and bad sizes, and expects an error instead of a
  crash.
- **A broken control** for the lint: a fixture with each kind of unchecked access, which must be reported.

## Decided

| Date | Decision | Source |
|---|---|---|
| 2026-12-14 | Safety work runs in the Codex lane beside Phase 0 | roadmap |
| 2026-12-16 | Count obligations removed, not unsafe sites. Codemod first, then fanout, with a lint and a 5 to 10% review | roadmap |
| undated | MM core gets individual pilots only | roadmap |
| 2026-12-19 | Checked user buffers and checked sizes come first, after Codex finishes its current work, or earlier if a Claude lane is free | user |
| 2026-12-19 | User-mode COM and heap ownership becomes a separate roadmap item | user |

These families do not come before the pure-Rust work.

## Owners (proposed, not assigned)

- Families 1 to 5: Codex.
- Individual win32k fixes: rustconv-speedrun, already routed.
- `raw_user_access` fix and the 32-bit multiply lint: lint-rs.
