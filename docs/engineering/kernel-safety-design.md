# Kernel safety design

## Pilot boundary

The Object Manager receives a kernel caller's counted type name at
`ObCreateObjectType`. Registration uses the name for directory lookup, a pool
copy, tag generation and default object selection. The old code walked a raw
pointer, made two unchecked slices for exact comparisons and loaded an ULONG
from the name on ANSI conversion failure. A single-unit name need only have
two readable bytes and two-byte alignment.

The stable `no_std` crate `sdk/lib/rust/kernel-safety` takes named fields, so
the ABI layout stays in ntkrnl-sys and host tests need no Windows imports.
`UnicodeParts` can hold arbitrary bits. Constructing it gives no access to
memory. Its unsafe `with_units` method checks shape, then lends a shared slice
to a higher-ranked callback. The result type is independent of the borrow.
A callback can copy out a raw address, but dereferencing it later requires
a new unsafe justification. The crate allocates nothing and takes no locks.

### Who establishes each condition

| Condition | Responsible party |
|---|---|
| Readable initialized descriptor, trusted origin and stable contents through the last use | Kernel caller. The entry point rejects null and misaligned name descriptors before reading fields. |
| Even byte length within capacity, nonempty buffer non-null and aligned, no address wrap or oversized slice | `with_units` before its single slice construction. Empty input produces an empty slice without touching storage. |
| Live provenance, initialized prefix in one allocation, residency at the current IRQL, no concurrent mutation or exclusive access | Unsafe caller for the full callback. No external calls, lock changes or reentry during the pilot borrow. |
| No safe writes through the view and no escaping reference | Shared slice and `for<'view> FnOnce(&'view [u16]) -> R` enforced by Rust. |
| Nonempty name, no path separator, exact case and length | Object Manager policy. Embedded zeros and unpaired surrogates remain counted code units. |

User pointers require capture into stable kernel storage before use. A probe
alone does not prevent a racing unmap or write. Do not use this view for
device memory, volatile accesses, mutable output or storage that can be
freed by a callback.

### Behavior and remaining unsafe work

Malformed shapes and empty names return STATUS_INVALID_PARAMETER. A separator
returns STATUS_OBJECT_NAME_INVALID. The callback returns an owned kind and
fallback key before directory locking. File and WaitablePort retain their
special offsets and UseDefaultObject still takes precedence. Lookup, pool
ownership, ABI calls and output publication retain their existing contracts.

Three bounds matter even for valid names.

- Only the counted prefix is readable. The fallback key uses two little-endian
  UTF-16 units, supplying a zero high half for a single unit.
- The ANSI converter in `rtl-strings/src/cabi/mod.rs` can allocate Length + 1
  bytes. Copy at most four initialized bytes into a local space-filled tag.
  This preserves the successful conversion and free sequence.
- The same module's RtlCopyUnicodeString writes an entire WCHAR if any space
  remains. Round the destination capacity down to whole units so an odd spare
  byte never permits a two-byte terminator. The source descriptor is unchanged.

## DOS device symbolic links

`ObpProcessDosDeviceSymbolicLink` walks captured targets during drive-map
updates. The old loop read unit zero before checking the count, including
after consuming the entire DOS prefix. `ob-rust/src/dos_name.rs` inspects
only counted units. It returns a nonempty range and whether to enter the DOS
directory. The range ends at the next separator or the count. Directory
lookup receives just that range with no spare capacity. Empty or malformed
components exit through lookup cleanup. Drive-letter detection copies one
unit before calling the kernel upcase routine.

A shared slice ending before lookup is only half the lifetime argument.
`ObpLookupEntryDirectory` releases the previous context object on every
lookup. A nested link therefore needs its own reference while its target
is being consumed, even between callbacks. Acquire that reference while
the context still owns the link. Release it after the last component or
on failure. The outer caller keeps the original link alive. The target is
captured before insertion and freed by the link delete procedure.

Recheck the aligned DOS prefix on each nested target as at
`ReparseTargetPath` in `ntoskrnl/ob/oblink.c`. Preserve the 32-reparse
limit and the existing directory lock handling. The previous Rust
`continue` resumed the inner scan and skipped the prefix check.

The host integration test `tools/vibeos-test/tests/ob_names.rs` imports the
shipping name policies. It runs in `check-tooling` under `rust:vibeos-test`.
It exercises counted parsing independently of the kernel lookup and
reference-count machinery.

## Object path lookup and reparse

`ObpLookupObjectName` receives a kernel capture. Inspect it for an empty,
relative, absolute, DOS root or DOS-prefixed path before reading any units.
The DOS shortcut retains the alignment requirement even though comparison
uses only counted units. Each component leaves the following separator in
the suffix. Advance its buffer, length and capacity together. Only a
nonempty component goes to directory lookup.

A parse procedure can free the old capture. After STATUS_REPARSE classify
the replacement and restart from its descriptor, including for relative
paths under a handle. STATUS_REPARSE_OBJECT instead resumes on the returned
object without consuming another component. Both transitions consume the
same 30-attempt budget in the main loop. Switching from a referenced root
to the global root releases the handle's reference once. Traverse checks
use the held parent reference directly. A relative reparse under a handle
has also dropped that reference before the callout, so the new walk must
never check a parent from the previous path.

`ObpParseSymbolicLink` validates the suffix against the full path before
moving bytes. A direct object reparse preserves the resolved prefix. A
normal reparse replaces it. The layout uses UTF-16 units, trims one
duplicate separator and checks the 0xfff0 byte limit before allocation.
The destination needs space for a whole final WCHAR. Move the suffix
before copying the target because the old and new suffix can overlap.
Rebase the suffix from the saved offset in the live allocation. Neither
a shared borrow nor an offset calculation uses the freed buffer.

## Evidence and rollout

`./vibeos-cli check-tooling` runs the crate's unit tests and the explicit
`misuse` integration target in the `rust:kernel-safety` stage unless
`--no-tests` is set. To run them directly and check the Object Manager's
name policy on the host, use the following commands from the checkout root.

```sh
cargo test --locked --offline --manifest-path sdk/lib/rust/Cargo.toml -p kernel-safety
rustc --edition=2021 --test sdk/lib/rust/ob-rust/src/type_name.rs -o .cache/type-name-test
.cache/type-name-test
```

The misuse test links and runs a valid client, then demands the expected
diagnostics for calling without unsafe, writing through the view, saving the
borrow and returning it. Test the boot path separately on all three
architectures through the full gate. Submit the pilot alone.

Review each expansion by recording what was checked, who owns the storage,
where the borrow ends, what calls can invalidate it and which operations
remain unsafe. Count calls across wrappers and explicit blocks. Changing a
spelling or hiding a store in a closure supplies no new guarantee. The
unsafe surface baseline for kernel-safety includes its test calls.

Keep other subsystems separate. Before considering a list abstraction,
coordinate with the SMP memory-corruption investigation and establish lock,
membership and reclamation rules. IRP views need completion and cancellation
lifetimes. Pool ownership needs a unique owner, matching allocator and tag,
transfer rules and valid free IRQL. Each needs an isolated pilot and misuse
tests before any mechanical expansion.
