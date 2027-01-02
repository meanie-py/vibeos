# Which safety families to adopt next

Updated 2027-01-01. The win32k callback and size pilots have landed. The I/O manager
pilots owned kernel handles. Win32k uses `UserPtr` and `UserSlice` for an initial
group of already checked copies. lint-rs takes the broader handle rollout
after the pilot lands. Track progress by the obligations each caller gives up.

Parent: roadmap Phase 1 item 1, Phase B. Design: `kernel-safety-design.md`.

## Recommendation

Adopt the families in this order.

1. **Checked user buffers**, starting in win32k.
2. **Checked sizes** for allocations and copies.
3. **Kernel handles.**
4. **Locked pages (MDLs) and process attach.**
5. **More of the families that already have tools**: object references and pool memory.

Families 1 and 2 come first because system calls handle user pointers and sizes everywhere, and any
program can reach that code.

**Next round, after checked user buffers** (candidates, approved by the user on 2026-12-19): typed system-call
entry points, a guard for the USER lock, initialised-only output, user pointers tied to a process attach, and a
fault policy. See "Next round" below. The first is the goal the others build toward.

## How this is ranked

Unsafe code count times how easily a program can reach it. Two adjustments:

- **The unsafe count is per crate, not per family.** `usbhub3-rust` has 3,936 counted sites and
  `portcls-rust` 2,671, but both sit behind a device. `win32k-rust` has 5,661 and is reached directly by
  system calls.
- **Volume alone does not decide.** The roadmap already rejects the raw unsafe count as a goal: measure
  the manual obligations that a type takes over.

| Family | Manual sites | Reach | Type at survey |
|---|---|---|---|
| User buffers | not countable by name, see below | direct, any program | partial |
| Sizes | not counted | direct, any program | none |
| Kernel handles (`ZwClose`) | 888 in 67 crates | indirect | none found |
| MDLs | 147 in 27 crates | sockets and file I/O | paging and USB transfer guards only |
| Process attach | 58 in 8 crates | direct in places | none found |
| Object references | 1,118 in 48 crates | direct | `ObRef`, with a codemod |
| Pool memory | 2,610 in 92 crates | direct and indirect | `PoolBox`, with a codemod |

These are historical text matches on `af42ac4e654`. For current comparisons use the
adoption report over the same files at both commits. `typed.callback_reply` counts
calls to the win32k adapter. `typed.byte_len` counts extent constructors. Neither
measures how much unsafe work remains behind a call.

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
| `CallbackReply` | a single scoped return from `KeUserModeCallback` | `copy::<N>()` for a complete byte array or `copy_suffix_into` for the output end of a checked layout |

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

**No ignored results.** Rust already warns when a `Result` is dropped, but win32k's helpers return `bool` or
`NTSTATUS`, which can be ignored without a warning.

- Every probe and copy returns a `Result`, or carries `#[must_use]` until it is converted.
- `let _ =` hides the warning. About 30 places do it with a probe or copy today. Some are right, because the operation
  has already succeeded and the C ignores the failure too. Give those a named method, `.ignore_fault("reason")`, and
  make plain `let _ =` on these functions a lint finding.

**Order of work:**

1. The `CallbackReply` pilot covers `co_IntCallWindowProc` and `co_ClientImmLoadLayout`.
   They respectively allow an extended reply and require an exact match. Both consume
   the result before re-entering USER. Other callbacks still need individual review.
2. The `dcutil.rs` pilot uses `UserPtr` for DWORD results and `UserSlice` for
   four signed rectangle coordinates. Use `copy::CALLER` only for byte-aligned
   transfers that probe immediately before copying. Keep separate preflight
   checks wherever a caller has to validate output before doing work.
   The next candidates are the sites the extended lint reports.
3. Structures with a size in their header, together with family 2.
4. The remaining win32k `Nt*` functions, then replace win32k's own helpers with the shared types.

**Done when** no `Nt*` function in win32k takes a raw user pointer past its first lines, and the fixed
lint has an empty baseline.

## Family 2: checked sizes

**The problem.** Size arithmetic uses plain integers. The C's `sizeof` makes a product 64-bit on 64-bit
kernels, and a port can lose that by multiplying in `u32`. Nothing in the type shows whether a size was
checked.

**The pilot.** `ByteLen::array::<T>(count)?`, `checked_mul` and `checked_add` produce
extents no larger than `isize::MAX`. Narrow to ULONG with `as_u32` only at the ABI.
The callback allocator reuses one extent for allocation and clearing. The GDI outline
and rectangle array keep their tighter signed 32-bit limit. Both pass a `ByteLen` to
`TaggedPool::try_buffer`. The outline drops locally and the region takes its finished
array via `PoolBuffer::into_raw`. Use the same checked extents for the planned `UserSlice`.

**Order of work:** win32k allocations whose size contains a multiply; then ioctl handlers in afd, ks and
the file systems. A lint can list allocations that multiply in `u32`.

**Proof:** Kani on the arithmetic, over full-range inputs.

## Family 3: kernel handles

The pilot covers the two event helpers in `iomgr-rust/src/ioevent.rs` and the
three link routines in `symlink.rs`. Use the `kernel_handles()` binding in that
crate's `lib.rs` as the template. The owner closes a kernel-table handle. An
`ObRef` or `MaybeRef` separately owns a reference to an object.

1. Start at a reviewed passive entry and pass its token down. Require
   `OBJ_KERNEL_HANDLE` on the open itself. Skip borrowed, process-local,
   protected and pseudo handles, and any site that needs the status of `ZwClose`.
2. Call `kernel_handles().open(&token, |out| ...)`. Keep the exact status,
   including informational success. Errors convey no ownership even with a
   written output slot. Borrow via `as_raw()` only while the owner lives.
3. Drop at the original cleanup point. Use an explicit `drop` when other cleanup
   follows. Transfer ownership with `into_raw()` only on a successful handoff.
   In particular the event routines release the temporary object reference
   before transferring the handle. Making a link temporary consumes no handle,
   so deletion closes it even when that operation fails.
4. Decline a mechanical rewrite if the scope crosses an IRQL change, an attach,
   an unknown callback, a conditional close or a different cleanup order.
   Review the native call chain even when the token borrow compiles.

The census reports direct `ZwClose` calls and typed open sites separately. The
former includes ineligible handles and the latter can serve several exports.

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

## Next round: five candidates

These come after family 1, because all of them use its types. Order (decided 2026-12-19): A, then B and C in either order, then D
with family 4, then E. E touches the trap handlers and should not share a batch with anything else.

### A. Typed system-call entry points

**Goal:** a raw user pointer never reaches the body of a system call. Today each `Nt*` function takes raw pointers and has
to remember to check them. Here a generated wrapper builds the checked types, and the body is an ordinary Rust function
that has no raw pointer to misuse.

```rust
// Generated. Keeps the exported name, the ABI and the table slot.
#[no_mangle]
pub unsafe extern "system" fn NtQueryThing(h: usize, class: usize, buf: usize, len: usize, ret: usize) -> NTSTATUS {
    let caller = Caller::current();              // previous mode, read once
    to_status(query_thing(
        caller,
        HANDLE::from_arg(h),
        class as u32,
        caller.out_bytes(buf, ByteLen::from_arg(len as u32)),
        caller.out_opt::<u32>(ret),
    ))
}

// Hand-written. No raw pointers.
fn query_thing(caller: Caller, h: HANDLE, class: u32, buf: UserOutBytes, ret: Option<UserPtr<u32>>)
    -> Result<(), NTSTATUS>
```

**Where the types come from.** The service tables hold only a name and an argument count (`ntoskrnl/sysfuncs.lst`,
`win32ss/w32ksvc32.h`, `w32ksvc64.h`). So the generator needs a new checked-in description for each converted service: for
each argument, whether it is a value, a handle, an input, an output or both, and which argument holds its length.

- Seed it from the Rust signatures and from the annotations in our C headers (`_In_reads_bytes_` and similar). Do this
  while those headers are still in the tree.
- The annotations can be wrong. A person checks each service when it is converted.

**Where the code goes.** A new command in `tools/vibeos-codegen`, beside `ssdt` and `w32k-napi`, which already generate the
tables from the same files. It writes one file of wrappers per crate. The existing check that compares generated files with
their source covers it.

**Architectures.** One body serves all three. The wrappers differ only where the tables do: win32k has separate 32-bit and
64-bit lists. Wrappers take pointer-sized arguments and narrow them, as the table declarations do now, so i386 name
decoration stays correct. A 32-bit program on a 64-bit kernel is converted in user mode first, so it arrives through the
same wrapper.

**Two details that can go wrong:**

- **Calls from inside the kernel.** Some kernel code calls `Nt*` functions with kernel pointers. `Caller` records the
  previous mode, so a kernel caller is allowed but visible. Code inside win32k that calls `NtUser*` or `NtGdi*` directly should
  call the body instead. List those callers before converting a service.
- **Return values.** Kernel services return a status. Many win32k services return a handle, a count or a `BOOL`, and set the last
  error. The description must name the failure value. Don't take it from `w32ksvcfail.h`: that file lists what a call returns
  when a thread can't become a GUI thread, which is a different case.

**Migration.** One service at a time. A service with no description keeps its present raw function and its table entry, so the
tree works at every step. That is the escape hatch, and the number of services using it can only fall. Start with services
that have one fixed-size output, then those with a length, then those with nested pointers.

**The `raw_user_access` lint.** It finds system calls by the text `pub unsafe extern "system" fn Nt`. A converted body no
longer matches, so the lint would stop looking at it. Change the lint in the same commit as the generator:

- Each service in the tables must be either converted or scanned. The two counts must add up to the table size.
- A converted body may not take a raw pointer, or get one back out of a `UserPtr`.
- The current scan stays for unconverted services.

**Done when** the escape-hatch count is 0. The lint then only has to guard the few functions that unwrap a user pointer.

### B. A guard for the USER lock

win32k has one global lock. About 310 calls take it and 343 release it, because a function with several exits has to release
it at each one.

- `UserExclusive::enter()` and `UserShared::enter()` return a guard that releases on drop. After migration, a direct call to
  `UserEnter*` or `UserLeave` outside the guard's module is a lint error.
- Functions that need the lock take `&UserExclusive`. That replaces a run-time assertion with a compile error.
- **Calls out to user mode have to drop the lock and take it again.** Codex's `adopt-user-callouts` already wraps this in
  `outside_user`. Make it a method that borrows the guard mutably, so no reference to a window can survive the call.
- **Watch the order of drops.** Object references released at the end of a function must go before the lock does, as they do now.
- The lock can be taken recursively, and some helpers run with it held or not. Start with the outer `NtUser*` functions.

### C. Initialised before published

A copy to user mode should accept only memory that has been written. Fresh pool memory is not cleared, and a C struct can have
padding bytes that no field assignment sets.

- Pool memory comes back as `MaybeUninit`. Filling it returns a slice of the part that was written, and the copy takes that
  slice. So the amount copied is the amount filled, not the amount requested.
- `UserPtr::write` takes only types with no padding, checked when compiling. A type with padding is built in a zeroed buffer,
  field by field, and copied out as bytes. Zeroing a struct and then assigning it as a whole is not enough, because
  Rust may leave the padding unset.
- Test with Miri, which reports reads of uninitialised memory, padding included.

### D. User pointers tied to a process attach

A user address means something only in its own process. This extends the attach guard in family 4.

- `UserPtr<'p, T>` carries the lifetime of an address space. For the current process that is the system call. For another
  process it is the attach guard, so the pointer cannot be used after the detach.
- Addresses stored in kernel objects, such as a thread's TEB or a window's buffer, are kept with their process. To read one you
  have to attach to that process first.
- The reverse also has to hold: while attached elsewhere, the caller's own pointers must not be usable. A lifetime cannot show
  that alone. Have the guard take the `Caller` value until it is dropped.
- Two processes cannot be told apart by type. Add a debug check that the pointer's process is the attached one.

### E. A fault policy

**Rule:** only the designated copy routines may fault on a user address. They recover through a table that maps the faulting
instruction to a recovery address, as Linux does. Any other unhandled kernel fault on a user address stops the system with a
bugcheck, on every architecture.

**Today:**

| Architecture | Protected copy recovers by | Other unhandled faults on a user address |
|---|---|---|
| i386 | a table with two entries (`ke/i386/safecopy.rs`) | bugcheck |
| amd64 | structured exception handling (`ntoskrnl/kmsafecopy.c`) | bugcheck |
| arm64 | structured exception handling, same file | a compatibility fallback skips the instruction and a load reads zero |

**Work:** write the copy routines for amd64 and arm64 in Rust or assembly with table entries, then remove the arm64 fallback.
This also removes one of the last C files in the kernel.

- **Handlers in drivers must keep working.** A Windows driver may touch user memory inside its own `__try`. So the order is: page in
  if the address is valid, then our table, then the normal search for a handler, then the bugcheck.
- **The arm64 fallback may be hiding real faults.** Removing it can turn a boot that works into a bugcheck. It already writes a record to
  the flight recorder (`OP_KERNEL_DATA_FIXUP`). First count those records across the whole arm64 test ladder and fix each source. Then
  make it a bugcheck in debug builds, and then everywhere.
- **This does not catch a raw access to a valid user address**, because that does not fault. The CPU features for that are SMAP on amd64
  and PAN on arm64. They are a possible later step, once the copy routines are the only legitimate path.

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
| 2026-12-19 | The five candidates under "Next round" follow checked user buffers | user |
| 2026-12-19 | Their order: typed entry points, then the USER lock guard and initialised output, then attach-scoped pointers, then the fault policy | user, relayed by control-plane |
| 2026-12-19 | User-mode COM and heap ownership becomes a separate roadmap item | user |

These families do not come before the pure-Rust work.

## Owners (proposed, not assigned)

- Families 1 to 5, and the next round: Codex.
- Individual win32k fixes: rustconv-speedrun, already routed.
- `raw_user_access` fix, including its part of candidate A, and the 32-bit multiply lint: lint-rs.
