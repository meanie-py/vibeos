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
a new unsafe justification. This view allocates nothing and takes no locks.
The owned form below uses a tagged pool allocator.

### Who establishes each condition

| Condition | Responsible party |
|---|---|
| Readable initialized descriptor, trusted origin and stable contents through capture | Kernel caller. The entry point rejects null and misaligned name descriptors before reading fields. |
| Even byte length within capacity, nonempty buffer non-null and aligned, no address wrap or oversized slice | `with_units` before its single slice construction. Empty input produces an empty slice without touching storage. |
| Live provenance, initialized prefix in one allocation, residency at the current IRQL, no concurrent mutation or exclusive access | Unsafe caller for the full callback. Capture validates shape before calling the allocator and holds no borrow across it. |
| No safe writes through the view and no escaping reference | Shared slice and `for<'view> FnOnce(&'view [u16]) -> R` enforced by Rust. |
| Nonempty name, no path separator, exact case and length | Object Manager policy. Embedded zeros and unpaired surrogates remain counted code units. |

User pointers require capture into stable kernel storage before use. A probe
alone does not prevent a racing unmap or write. Do not use this view for
device memory, volatile accesses, mutable output or storage that can be
freed by a callback.

### Behavior and remaining unsafe work

Malformed shapes and empty names return STATUS_INVALID_PARAMETER. A separator
returns STATUS_OBJECT_NAME_INVALID. The private copy supplies the kind and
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

## Owned references, captured names and pool storage

### One count per ObRef

`ob-rust/src/ownership.rs` binds the existing ntkrnl-sys object routines
once, including the x86 calling convention. Use `OBJECTS.adopt` only when
the caller transfers a count it already owns. Use `OBJECTS.acquire` while
another hold protects the increment. Both constructors are unsafe and
reject null. A guard holds exactly one count. Moving it to the parent slot
releases the old parent. Clearing the slot releases the current count.
Early returns run the same destructor. Deliberately forgetting an owner
can still leak it.

The guard exposes a raw address. A reference count does not establish
exclusive access or even immutability, so there is no Deref, safe field
access or implicit clone. All owners are confined to one thread. A
constructor must account for IRQL and deletion callbacks at every drop.
The types cannot enforce lock order, prevent arbitrary unsafe foreign
code from releasing the same count, or prevent use of an escaped raw
address by other unsafe code.

In `ObpLookupObjectName` only a handle root has an owner. The global
root stays borrowed. Directory and parent holds end after lookup cleanup
and before parse callouts. The parse input has a separate guard because
the callback can overwrite the result slot. Keep the count through
`ObpCalloutEnd`. In DOS traversal the outer link stays borrowed and
nested holds end before releasing the lookup context. In
`NtQuerySymbolicLinkObject` the guard drops after unlocking.

### One owner for each name allocation

`NAMES.capture` copies a trusted kernel name into ordinary paged pool.
The source must be stable through allocation and copying. Shape checks
precede allocation. Copy only the counted prefix and zero all remaining
whole units. Zero capacity requires no allocation. The capture remembers
the matching free routine and tag. Its `units()` borrow prevents destruction
or transfer until the last read. `parts()` is a raw snapshot for a
read-only call. `into_parts()` consumes the owner when foreign code takes
responsibility for freeing the allocation.

Type registration now performs a single capture before name inspection
and lookup. The same bytes determine the policy, directory key, ANSI tag
and published name. A collision or object allocation failure drops the
capture. On success the header owns it and the type aliases it. Under
pool exhaustion allocation failure can now precede a separator or
collision diagnostic. This avoids reading caller storage under the lock.
For component insertion, copy before publishing the entry and transfer
only after insertion succeeds. Both paths use the existing ObNm tag.
Do not adopt user buffers, lookaside blocks, mutable reparse paths or
device memory into this immutable owner.

### One owner for temporary pool storage

`TaggedPool::try_boxed` moves an initialized value into fresh, exclusive
storage. The unsafe caller supplies matched kernel callbacks and ensures
that residency and IRQL permit access, destruction and free. A zero-sized
value skips allocation. On exhaustion or insufficient alignment the input
drops and construction returns `None`. A misaligned block goes back untouched.
The same allocation guard owns the bytes for `CapturedUnicode`.

`PoolBox<T>` lends its value through Rust borrows. Drop destroys the value
before the allocation guard frees the original base with its original tag.
Moving the box preserves the address, but a mutable borrower can replace
the value. Code with internal pointers must prevent replacement and finish
all foreign access before borrowing again or dropping the owner.

`ObOpenObjectByName` uses one nonpaged box for its temporary buffer. Five
manual frees disappear. The code takes disjoint field addresses once,
before capture or access-state setup can install internal pointers. Nested
resources still have their own cleanup rules. A failed QoS probe releases
the descriptor already captured. A caller-supplied access state gets its
previous descriptor back before capture cleanup unless a callout replaced
the temporary one. Only a successfully created local state needs deletion.

### Temporary native buffers

`PoolBuffer<T>` is the storage owner underneath `PoolBox<T>`. Its unsafe
`adopt` constructor accepts the allocation base, its tag and the matching
free routine. Null produces `None`. T records the pointer type used by
the caller. A USB request may allocate only the selected arm of a larger
union, so even a shared reference to a complete T would overstate what
the allocator provided. The owner exposes only `as_ptr()` and never runs
a T destructor. Access still requires the native size, initialization,
alignment and synchronization checks.

The pilot keeps each free at its previous point with a consuming drop.
An earlier return now drops the owner automatically. That is legal only
after all borrowers have finished and at an IRQL suitable for the pool.
Three examples illustrate what to verify when reviewing a caller.

- `USBH_SyncSubmitUrb` waits for pending I/O on the IRP's completion event.
  The separate timeout event alone would be insufficient.
- `IssueUniqueIdChangeNotifyWorker` copies the identifier into the work
  item's IRP buffer before submission. The worker can release its source.
- `PiProcessSingleNotification` calls each subscriber synchronously.
  The caller keeps the notification through the walk and releases the
  guarded mutex before dropping the owner.

The shared allocation model checks null, explicit drop and scope exit
with a symbolic tag and a pointer type wider than the backing storage.
Compiler tests reject direct dereference, reuse after drop, safe adoption
and sending an owner to another thread. These checks assume the callback
contract and cannot show that a device or native caller has stopped using
an address.

### Scoped spin locks and IRQL

`ntkrnl-sys` already provides the native guard and the branded
[`RunToken`](archive/execution-context-ownership-model.md). The guard
stores the previous IRQL and calls the architecture's matching Ke release
routine on drop. The new `kernel_safety::SpinLock<T>` keeps the zeroed
native word and its protected value private. Sharing a lock requires
`T: Send` because successive holders can run on different threads.

The adapter passes `RunToken::acquire` to `SpinLock::with`. This unsafe
boundary requires one consistent lock protocol, resident storage, legal
entry IRQL and lock order, and a body legal at DISPATCH_LEVEL. The token
is borrowed exclusively until the call returns. The body gets only a
scoped mutable borrow of the value. It cannot return that borrow, move
the entry token into a wait, or forget the guard. On early return the
guard restores IRQL before the caller receives the result.

| Region | Evidence and obligations |
|---|---|
| Object Manager entry | In thread context, read the current level. Mint a scoped Passive or Apc token. Only `Waitable` levels enter the adapter. An unexpected higher level violates the caller contract and trips an assertion. |
| Holding the lock | The native guard raises to DISPATCH_LEVEL. The body may use resident data. No blocking, pageable access, recursive acquisition or callout that can reenter the table. |
| After release | The original IRQL is restored. Only now may the caller free the detached array and release the process reference. |

This enforces token use within a Rust region. Existing raw calls, a second
unsafe token mint, a copied raw address, or an implicit destructor can
still violate the IRQL rules. A waitable level alone also says nothing
about APC delivery, lock order or whether a particular wait is legal.
Future pageable APIs should borrow the existing token with the narrowest
applicable level bound. A raw spin guard exposed by itself could be
forgotten, which would end the loan without restoring IRQL.

The first caller is the inheritance table in `ob-rust/src/inherit_list.rs`.
Publication, activation, filtering and removal share one lock. A slot owns
its process reference and array. Its thread and handle-entry pointers are
identity keys. Removing a slot moves it out before cleanup. Filtering
reads a bounded array under the lock, so the original paged allocation
becomes nonpaged. The existing limit is 16 staged arrays of at most
4,097 pointer widths each, including the original parent field. Temporary
captures before publication also consume nonpaged pool.

### Native lock scopes

Use the six scoped methods on `ntkrnl_sys::token::RunToken` when NT
already owns the storage and defines the locking protocol. These methods
live beside the token in `ntkrnl-sys/src/locks.rs` so they can call the
architecture's actual bindings. Each borrows the token exclusively and
keeps the cleanup private. The callback receives neither a guard nor a
Rust reference to the foreign data. Return a result to perform further
work after release, including a retry, output copy or potentially blocking
cleanup.

| Method | Protocol | First use |
|---|---|---|
| `with_push_lock` | Enter a critical region, acquire shared or exclusive, release in that mode, then leave. | Handle allocation rechecks the free head under exclusive access and retries failed shared claims after unlocking. |
| `with_resource` | Enter a critical region. An unsuccessful acquisition skips the body and release, leaves the region and returns `None`. Success releases before leaving. | The module query waits for exclusive access. Unexpected failure returns `STATUS_INSUFFICIENT_RESOURCES` without walking the lists. |
| `with_fast_mutex` | The regular Ex pair raises to APC_LEVEL and restores IRQL. | UUID refill and allocation return status through the scope. Output writes follow release. |
| `with_guarded_mutex` | The Ke pair handles special APC suppression and restoration. | Shadow directory lookup and DOS drive map updates. |
| `with_spin_lock` | Reuse the native spin guard, including when already at DISPATCH_LEVEL. | The private I/O timer queue uses this protocol inside `SpinList`. Even idle dispatch reads the count under the lock. |
| `with_queued_spin_lock` | Pin one in-stack queue handle. Use its original address for release and restore the saved IRQL. | Insertion and removal on the global executive resource list. |

At an unsafe entry, claim only the context the caller guarantees.
`BelowDispatch` represents a thread at PASSIVE_LEVEL or APC_LEVEL.
`AtMostDispatch` also covers a DPC and permits only the spin pair of
these six methods. An interrupt token cannot acquire either kind of spin
lock. These bounds are compile-time restrictions. Token creation and
renewal check the IRQL against the claimed class in
debug builds. Release builds rely on the caller. A numeric level alone
cannot establish thread context or APC delivery. The caller must supply the correct class, a live
initialized lock with suitable residency, the same protocol used by
other holders, legal lock order, and a body whose calls and destructors
are legal while held. In particular, never mix queued and ordinary spin
operations on one lock. Raw access to foreign data still needs independent
lifetime and aliasing guarantees.

The storage class, USB storage and USB port drivers use ordinary
`with_spin_lock` scopes on existing native lock words. Return the
decision or claimed IRP from the scope. In particular, a successful
USB wake claim detaches the IRP while locked, then completes it after
release. A missing cancel routine leaves completion to the cancel path.
The cancel lock and locks acquired at DPC level have separate release
rules. The scope guarantees release and IRQL restoration. Raw lookup
results still require their own lifetime contract after unlock.

### Where execution tokens come from

The only public entry constructor, `with_token`, lends the caller a
`RunToken` with a lifetime chosen inside the constructor. An exported NT
routine or registered native callback establishes the context once.
For instance, the NPFS dispatch table, timer and cancellation callbacks
each start a region. A helper such as `NpCancelWaiter` takes an exclusive
borrow of the dispatch token. A worker scheduled to run later gets its
own token from the worker trampoline. The two CPU accounting queries use
`AnyIrql`, which grants neither spin-lock nor wait permission.

`scan_token_entries` in `tools/vibeos-lint/src/rules/token_entries.rs`
checks the source file, top-level function, ABI, export where applicable
and explicit level. Review a new row against the actual call contract or
callback registration. The rule rejects repeated assertions, calls inside
loops and closures, and attempts to pass the constructor around. Three
host model and misuse files exercise synthetic entry contexts. The rule
reads syntax before macro expansion and name resolution. It cannot prove
the runtime IRQL or rule out reentry through another ABI boundary.

A blocking operation consumes the token. Continue with the new token
from `wait_for` when possible. In a loop, `into_waits` consumes the original
token and each `WaitSequence::step` requires exclusive access, lending a
fresh lifetime at the **same** waitable level. A step requires the original
thread and a restored IRQL class. The passive interrupt worker uses this
for event and mutant waits. MM uses it for successive page reads, keeping
the exact APC-level debug check inside the broader `BelowDispatch` class.
Compile-fail clients cover overlap, escape, reuse, level escalation and
thread transfer. The dispatcher model performs two successive operations
and the protected-data proof checks a write and read in separate steps.

This migration adds two unsafe helper signatures in the I/O manager
(driver loading and the passive worker) and one in NPFS (named pipe
creation). Their parameters carry the entry token. Count these as unsafe
surface even though the helpers no longer select their own level.

### Private fast mutex data

For private static data, `ntkrnl_sys::locks::FastMutex<T>` keeps the
native event at a stable address. Startup claims initialization once and
publishes the initialized data with release ordering. A premature access
or a second initialization fails. A holder borrows the token and can
borrow the data only inside the callback. Sharing requires `T: Send`.
The UUID allocator now keeps its entire private cache here. Cache hits
also acquire the mutex so the timestamp, remaining range and clock/seed
bytes come from one generation. Copy results to caller storage after
unlocking. The cost is one lock acquisition per hit.
The device map and system lists are foreign
storage with other access paths. Keep their raw scopes until every accessor
can subscribe to a single data ownership contract.

The debug checks deliberately exercise both bad token entry paths. The
private mutex shares the native Kani harness. The unsafe baseline grows
by three in ntkrnl-sys (construction and two mutex methods) and three in
the host tests. Review the separate `Sync` implementation as well.

### Guarded data and native filter lists

`GuardedMutex<T>` and `FastMutex<T>` share one-time initialization in
permanent storage. A failed initializer cannot publish data. Only the
guarded variant disables special kernel APCs without raising IRQL. Its
caller must supply a waitable thread, resident lock storage, legal lock
order and no reentry. The lock lends a mutable borrow to the callback.
The lock and its value cannot be accessed independently.

The security reference monitor keeps both logon database heads in one
guarded value. The command thread uses a fresh wait-sequence step for each
create or delete after LPC returns. Deletion splices the incoming link
only after all checks and directory cleanup succeed. Final dereference
copies the LUID and takes the device map under the mutex. Subsequent
cleanup owns that map reference and needs no live session pointer.
The session model exercises the shipping chain including failed removal,
immediate free and a second lookup. It assumes serialized access and
models neither the object manager nor LPC.

Foreign locks retain their native layout. Large MCB operations take the
mutex from the same MCB as the base passed to the operation. A caller
that already serializes reset bypasses acquisition. Device-map operations
serialize reference changes and hand off final destruction after unlock.

The filter manager supplies separate list roles for file and stream
contexts. The native protocol inserts at the front and removes only the
first match. `take_first_native` leaves both link words unchanged for the
recipient, unlike the self-linking removal used on private lists.
Teardown detaches one node per acquisition, releases the mutex, then calls
the filter. Lookups return raw addresses with no guarantee of continued
membership after release. The `FsRtlContexts` guest test checks order,
link preservation and mutex availability during the callbacks.

### Private job membership and saved properties

`FastList<Role>` holds a private sentinel beside a `FastMutex<()>`.
Initialization writes the circular links at the final address before
publishing the mutex. Each access lends an exclusive branded list under
the mutex at APC_LEVEL. The job manager publishes a detached
`EJOB.JobLinks` ticket before handle insertion. Final deletion searches
from the protected head and retires only a matching member. This costs
a linear walk per deletion and tolerates teardown before publication.
The object manager must keep the job pinned through that call.
`EPROCESS.JobLinks` belongs to a separate list.

`PushLock<T>` uses the native zero-initialized word and the existing
critical-region adapter. Readers borrow `&T` and writers borrow `&mut T`.
Cross-CPU sharing requires both Send and Sync. Neither the borrowed
value nor a second mutable borrow of the token can cross the callback
boundary. Acquisition still requires a waitable thread, proper ordering,
resident lock storage and a body legal in a critical region.

The PnP interrupt-property fallback owns a private chain behind this
lock. Each paged-pool block owns one header and its checked byte tail.
A PDO address is an identity key only. Device removal must retire that
key before address reuse. Capture precedes exclusive acquisition so a
failed allocation preserves the previous entry. Replacement splices
in place and retires the old block after unlock. Shared lookup lends
a slice of MaybeUninit bytes for the native copy, preserving any
padding in binary inputs. No registry path or external layout changes.

The compiler tests reject a write through a reader, escaping borrows,
an attempted lock upgrade with the same token and DPC entry. Kani checks
both legal entry levels, a symbolic value written then read, and either
order of removal for two list members. Native exclusion is assumed.
Miri exercises the shipping store with a host allocator, including
empty values, failed replacement, two identities and repeated removal.
The guest `PsJob` test exercises non-FIFO closes and a query of the
survivor. `IoDeviceProperty` covers the public property API. The host
model directly exercises the interrupt fallback that registry hits skip.

### Spin-locked lists and I/O timers

`ntkrnl_sys::intrusive::SpinList<Role, T>` bundles the spin word, list
head and protected metadata in a single private static. The first locked
access initializes the sentinel at its permanent address. It lives apart
from `T`, so replacing the metadata cannot move a linked sentinel.
`with` borrows a spin-capable token until release. Only the scoped body
receives the list and mutable data, and neither borrow can escape.
The role and data must be Send for cross-CPU sharing. Native exclusion,
acquisition order, valid node storage and callback residency remain
unsafe entry obligations.

The I/O manager uses a private role for each device timer's embedded link.
Registration, start, stop, dispatch and removal all use this queue. The
device owns the nonpaged allocation. Its timer slot identifies the one
registered timer or is null. An enabled member contributes one to the
count. Re-registration changes the routine and context together without
another insert or a change in position or enabled state. Allocation happens
outside the lock. The second acquisition checks the slot again and an
unused allocation goes back to the pool after unlock. Both paths use
TAG_IO_TIMER (`IOTM` in memory).

Dispatch visits in order and stops at the last enabled timer. The lock
stays held during driver callouts. They must not wait or reenter this
queue. Removal waits for any running callout, finds the link through
the list, unlinks it, clears the device slot and adjusts the count before
unlocking. The device deletion path frees only a returned allocation.
The membership check costs a linear walk for a registered timer at
teardown. Device lifetime and exclusion of new registrations during
device deletion still belong to the I/O manager and driver.

Host tests exercise the shipping timer queue with mock device records
and KE callbacks. A competing registration is injected during allocation.
Miri exercises both success and failure, re-registration, retirement
and another dispatch after free. The compile-fail clients check private
fields, residency at a static address, token restrictions, Send bounds
and escaping borrows. Kani checks two devices with symbolic enable bits,
optional repeated stop and either removal order. It assumes the native
spin lock serializes operations. The queue adds no independent atomic
protocol. The guest `IoTimer` test requires a real DPC at DISPATCH_LEVEL
and a silent interval after stop on all three architectures.

### Deferred ownership

`kernel_safety::Callback<H, T>` allocates the opaque native header first
in a tagged nonpaged packet. The allocation remains at one address. Only
the private trailer is Rust data. A submitter moves the owner away before
calling a native queue, since a different CPU can already have freed the
packet by the time that call returns. An infallible publisher never gets it
back. A rejecting queue must retain nothing and returns the original owner.
The payload must be `Send + 'static`. The local box itself stays thread-local.
A transfer also requires the caller to establish residency and legal drop
and free on every destination CPU and at every possible IRQL.

The unsafe boundary is the native protocol. It must synchronize publication,
guarantee one terminal path, cease native header accesses before reclamation,
and return the exact submitted address and concrete type. Neither a raw
pointer nor the type of a callback proves those conditions. Double delivery
is outside the contract. The adapters use the following rules.

| Pilot | Who owns the last reference |
|---|---|
| I/O log retry | A fresh single-shot timer expires once. The DPC at DISPATCH_LEVEL transfers the packet to a private work item. Its worker copies the task, frees the packet, then runs at PASSIVE_LEVEL. The first submission still uses the static item. Ex snapshots callback and parameter before invoking any worker, including for later diagnostics. |
| Named pipe waiter | The packet owns a file reference. Under WaitLock only a successful timer cancellation returns the owner. On a loss, detach the IRP and let the DPC reclaim the entry. A matching pipe can defer many drops through a private list. All file releases and frees occur outside the lock. Quota allocation now includes the private trailer. |
| Passive interrupt | Each successful DPC insertion owes one completion. Reserve before publication, undo coalesced attempts, and release on callback exit or successful removal. Disconnect joins the worker and synchronizes the interrupt sources before closing the counter. Wait for all older invocations before freeing their common block. |
| Special kernel APC | The cancel request is pinned through a non-alertable kernel wait. Each packet owns a report, including allocation failure, rejected insertion and rundown. The caller keeps the initial count through submission. Event storage uses interior mutability. The report's Send implementation relies on that join. The request's Sync implementation permits only comparison of saved addresses and atomic publication of the result. |
| Normal kernel APC | The hard-error APC frees the packet in its kernel routine after Ke copies its normal arguments. Refusal and rundown finish the pending request directly. Normal delivery still uses the original normal routine. |
| User completion APC | The detached IRP already embeds a native APC. Queue refusal follows the existing rundown action, since no delivery will free the IRP. No added allocation. |

An empty DPC queue is insufficient. Ke removes the node and decrements
queue depth before invoking the routine. The current `KeFlushQueuedDpcs`
checks those depths. The new rundown counter joins the last context access
using acquire/release ordering even if a later delivery is cancelled.
It assumes interrupt disconnect excludes further producer accesses. It
does not join unrelated DPCs. Never rearm a one-shot packet or use these
timer cancellation rules for a periodic timer.

The host-only `kernel-safety-loom` package shares the shipping rundown
source with Loom atomics. Tests race removal against delivery, cancel
a second insertion while an earlier delivery runs, and exercise the real
packet owner under a modeled wait lock with a timer that may expire before
the DPC obtains that lock. They check visibility before joining and one
final payload drop. Loom models neither hardware interrupts nor the NT
scheduler. Stable and Miri tests exercise the concrete callbacks, including
rejection, early completion and a second handoff. Kani separately checks
packet ownership and sequential DPC accounting with bounded unwinding.
Run Loom through `check-tooling` or with the following command.

```sh
cargo test --locked --offline --manifest-path sdk/lib/rust/Cargo.toml -p kernel-safety-loom --lib
```

This pilot adds eight production unsafe functions and three model sites
in kernel-safety, four host-only Loom sites and a net three each in the
I/O Manager and NPFS. Review the separate Send contracts for the pinned
request report and the transferable file reference. Kernel APC rundown
is a terminal hook when invoked. It cannot replace normal kernel APC
delivery at thread exit, where this kernel checks for pending APCs.

### Interlocked accounting and local CPU state

For published NT counters, match the field width at every reader and
writer, including external declarations. Use sequentially consistent
operations for native interlocked transitions. Rust fetch operations
return the old value. A disk worker therefore queues on an increment
from zero and retires on a decrement from one. ClassPnP success counts
can change outside the spin lock, so the locked recheck and reset also
use atomics. A concurrent completion must recheck the threshold after
acquisition before reducing the error count.

PS notification counts are fast-path hints. The EX slot exchange
determines removal ownership and a lookup holds its own rundown
reference. Keep references to shared slots raw even while dispatching
callbacks. A registration or removal can run concurrently.

The LUID counter uses a private AtomicU64 with sequentially consistent
fetch-add. Only the counter requires eight-byte alignment. The output
uses the caller's LUID layout. In contrast, the I/O error log needs a
conditional update. A separate limit check and interlocked add could
admit competing allocations into the last available space.

A successful compare-exchange reserves the entire rounded allocation.
`Charge<LogBytes>` replaces the private 16-bit entry size in place.
It rolls back on pool failure, stays charged while queued or retrying,
and drops at the common release point. Relaxed ordering suffices for
quantity. The queue lock publishes the entry. The LPC envelope has its
own smaller budget. The worker checks the dump and string boundary,
reserves room for terminators and retires entries whose fixed part
cannot fit. It copies the trailing strings only after placing the names.

The two Ex processor queries use `RunToken::with_current_cpu`. A private
guard saves and restores the local interrupt mask, even on entry with
interrupts disabled. The scope exposes only copied fields through a
thread-bound view. Compute percentages and write caller outputs after
restoring the mask. Local clock exclusion requires an initialized PRCB,
a resident idle thread and exclusively local updates. This gives no
protection against remote writers, NMIs or a body that unmasks interrupts.

Loom races two reservations for the last space. Kani checks sequential
admission and rollback, plus counter arithmetic and interrupt restoration
against a mock CPU. Both Miri models run the same host code. Compile tests
reject retaining or sending the view. Real PRCB layout, interrupt
instructions, LPC consumers and kernel scheduling remain outside those
models. This step adds four ntkrnl-sys unsafe sites for the local scope,
one shared I/O cleanup function and one host model site.

Raw PRCB reads go through `cpu::pinned_prcb()`, which bugchecks (0x9, P4 `PRCB`) unless IRQL is at
least DISPATCH_LEVEL or interrupts are off. `scan_prcb_unpinned` rejects a bare `KeGetCurrentPrcb()`
without a `// PRCB: stale-ok` or `// PRCB: boot` reason. Adoption item: move its callers to the
token form (`with_current_cpu`, or a PRCB view borrowed from an IRQL guard), so the condition is
checked at compile time and the run-time check can go.

#### Per-processor statistics

`ntkrnl_sys::cpu::CpuCounter` selects one of seven aligned ULONG fields.
Each increment uses the current CPU at the instant of the update. The x86
kernel segments address the embedded PRCB directly (FS on i386, GS on
amd64). A single locked increment survives preemption and permits remote
atomic sampling. Derive the displacement from both binding layouts.
ARM64 needs a separate read of TPIDR_EL1, so mask interrupts before lookup,
use a wrapping atomic increment and restore the previous mask. All seven
counters are statistics. Relaxed sampling establishes no synchronization
with other state or consistency across a scan of processors.

`current_number` returns only a snapshot. A caller that targets an IPI
or holds a queue across operations still needs an independent pin. PS
samples each pair of activity fields inside one short masked region,
then combines the copies with the clock outside it. Both the boot MHz
and the local fault count require initialized storage and no concurrent
remote writes.

The host model exercises field selection, wraparound, sampling and
mask restoration using the portable implementation. Misuse builds
reject an unguarded increment or sample in safe code. Verify segment
offsets and native increments against the linked kernels separately.
Keep TLB shootdown, freeze and mutable scheduler state under individual
review.

### Worker queues and DPC stacks

`WorkerCounts` borrows the three atomic words of a resident executive
queue. Preserve the low three flags when charging worker units. Reserve a
dynamic slot before starting a thread and undo a failed start. Loom
races two starts at the limit. Kani checks sequential counter transitions.
Bumping the device number uses an independent wrapping atomic increment.

`IoGetStackLimits` first checks the thread stack. On the DPC path,
`CurrentCpu` reads the active flag and checks the bounds on the same CPU
under the saved interrupt mask. Only copied limits cross that scope.

### Dispatcher waits and stack storage

Use `wait_event`, `with_permit` and `with_mutant` only for indefinite,
non-alertable KernelMode waits on stable resident objects. The resume
token is fresh. A private guard returns the semaphore permit or releases
one acquisition on the same thread. Mutant abandonment transfers ownership
and requires a recovery decision. Alertable waits, timeouts, ownership
transfer and atomic signal-and-wait need separate protocols.

`with_reports` pins a notification event before initialization. Each
special APC gets one report on the shared request. The issuer holds a
count until submission ends so inline completions cannot signal early.
The issuer either observes the last decrement or joins through the event
before returning, including early returns. The last remote owner signals
after all request accesses. This depends on KE completing its event accesses
before the wait returns. Never swap the issuer stack, leak a report or
make its completion depend on the blocked issuer. The host test forces
a remote completion after wait entry.

### Page entries and private paging MDLs

`PteWord` decodes a copied native entry with architecture-specific dirty
and write bits. Publication uses a native-width atomic operation. Kani
checks the old word and final contents on exchange and both outcomes of
compare-exchange. MM still owns valid transitions, exclusive access against
non-atomic writers, PFN references, barriers and TLB maintenance.

`page_io` pins its completion event and status block. Only pending I/O
can retain them and must publish terminal status before signaling. The
caller retains the locked pages. Only a fresh private paging MDL may
transfer its temporary system mapping to this scope. Read the flags after
completion, synchronize executable reads on ARM64, then unmap once even on
I/O failure. Borrowed mappings, partial MDLs and pool MDLs are excluded.
Host models vary submission, completion, mapping and cache maintenance.
They cannot verify a driver or a hardware cache.

#### MM core after the teardown investigation

The MM pilot hold has lifted. Review each step independently. Existing
`PteWord` and `page_io` contracts cover entry words and paging I/O. Neither
keeps a VAD insertion position valid or holds a physical page reference.

1. `MiInsertVadEx` uses `vad_range::Layout` and an inclusive `VadRange`.
   Reject empty requests, unrepresentable page rounding and invalid alignment
   before searching. Check a selected base without rounding it into another
   gap. Automatic placement uses the lower of the search ceiling and
   `MM_HIGHEST_VAD_ADDRESS`. Fixed callers already measure size from the
   aligned base. The i386 layout places shared user data at 0x7ffe0000,
   above the search ceiling but below `MM_HIGHEST_USER_ADDRESS`. This is
   a host boundary test. The explicit shared-page VAD call in `procsup`
   currently runs only on amd64 and ARM64.
   The same checked endpoints supply the conflict lookup, inserted VPNs,
   secured byte bounds and returned address. Kani compares the production
   code at both widths with a wider arithmetic oracle. This does not prove
   the AVL search or the caller's original size calculation.
2. `vad_access::with_live` takes the address creation mutex and checks
   `VmDeleted` before issuing a thread-local `Address`. An invariant lifetime
   ties its `Position` to this acquisition. Insertion consumes both values
   and publishes under the same process's exclusive working set lock.
   Loom races insertion against deletion using this scope and modeled
   mutexes. Teardown must see exactly the successful insertions.
   Release the inner lock before updating process accounting. The outer
   scope releases the mutex even on deletion, a failed lookup or an abandoned
   insertion. Misuse builds reject escape, cross-process use, thread transfer
   and reuse. Kani checks the four outcomes with a synchronous model. This
   depends on native tree exclusion and normal return through the scope.
3. `mm::working_set` pairs each process acquisition with its native
   release in `ntkrnl-sys/src/inline/mm.rs`. Shared fault lookup copies
   only the VAD classification. Exclusive removal runs after all callbacks
   and before process detach. Insertion uses the already-guarded variant
   under the address creation mutex. The view supplies the process for
   every tree edit. Membership and the right to edit remain unsafe.
   `MiMakeSystemAddressValid` temporarily releases an existing native hold
   outside any borrowed view, replays the captured mode and checks the
   address again. Kani checks the mode, ownership and guarded-region model.
   The compiler rejects mutation through a shared view, scope escape and
   thread transfer. The system-cache working set has separate rules.
4. `mm::freelist::pfn_view` holds the PFN lock from lookup through the
   saved-swap copy or LRU handoff. Validate the physical limit, bitmap
   width, presence and entry geometry before deriving a pointer from the
   database base. A null link ends the walk. Invalid metadata or a handoff
   of page zero or a zero or saturated count raises `PFN_LIST_CORRUPT`
   with tag `PFNv` because these ABIs reserve zero for an empty result.
   Take the successor's reference before releasing the previous page and
   restoring IRQL. The caller owes a matching release for each handoff.
   Native MM still establishes the active union member, LRU membership
   and lock discipline. Keep boot before bitmap initialization, list edits
   and TLB maintenance separate. Misuse builds reject escaping views.
   Kani checks bitmap narrowing, link arithmetic for the modeled strides
   and one reference before unlock in a model of the database.

For each pilot, run the normal gates and the original amd64 `appstorm32`
teardown workload. Count a kernel crash as a regression signal. Record a
launcher hang separately as incomplete coverage until the launcher fix
lands. A clean run cannot establish that the reported race is gone.

### UART registers and caller buffers

The Cport NS16550 bank bounds eight byte registers. Read and write enums
select valid offsets. Use integer port numbers on x86 and volatile accesses
on ARM64. The caller supplies the bus, permission, mapping, device ordering
and serialization, including the divisor latch protocol. Host tests use
ordinary storage for volatile accesses and check port bounds without
executing privileged instructions.

`probe_capture_bytes` returns initialized arrays only after a protected transfer.
`probe_write_bytes` preflights before consuming an ID and protects the store
itself. A fault can still leave a partially written output or a consumed ID.
Use the real previous mode, process context and ABI alignment. Keep the
array small and validate any higher-level representation separately.
Host tests inject faults at byte boundaries. A copy gives no guarantee of
an atomic snapshot of changing user memory.

For these pilots the measured production unsafe surface rose by nine
sites relative to cf0fc212a25. The native bindings gained sixteen, Cport
and I/O lost three each and Ex lost one. Eleven further sites are host
models. The baseline also retires three unused Ex allowances. Review
ownership, synchronization and the remaining caller obligations directly.

### Intrusive membership and IRP ownership

A stable address solves only one problem for a LIST_ENTRY. It does not tell
us which list owns the link, whether a cancellation callback has claimed a
request, or when the containing record can be freed. Checking reciprocal
links would itself dereference pointers whose lifetime needs proof. Start
with a queue where every mutation, including cancellation, can use the
same lock. The named-pipe wait queue meets that requirement. The page
frame database, arbitrary foreign lists and lock-free SLISTs need their
own reclamation protocols.

#### Membership

The native head and every enclosing record have fixed, resident storage
before insertion. The unsafe boundary supplies that storage and the lock.
A record can contain several links. Each role gets its own type. Never
mix a waiting link with a deferred completion link, even where NT reuses
the same field for both phases.

* `List::with_exclusive` scopes the head to an exclusive borrow. The
  caller holds a private lock or has exclusive ownership of a local list.
  The sentinel never becomes a payload. No public iterator lends out
  references to the enclosing record.
* Insertion consumes a non-copy `Detached<Role>`. Selection sees a
  temporary `Linked` view. Extraction saves the successor, repairs both
  neighboring links and self-links the removed entry before handing it
  back. A consumer may immediately free or relink the record. No callback
  may mutate the rest of the list while the scan owns it.
* Arbitrary pointer removal is unsafe. Only the queue adapter uses the
  constant-time removal path. Its membership proof is the live pairing
  of the queue and context slots under the private lock. Cancellation
  and expiry do not search all waiters at DISPATCH_LEVEL.
* A terminal callback that must be destroyed outside the lock goes onto
  a private singly linked `Retired` stack. Push consumes the packet. Pop
  reads the next pointer before destruction. Only a successful one-shot
  timer cancellation makes the old queue pointer available for this use.
  Neither a shared lock-free stack nor concurrent reclamation is assumed.

#### Named-pipe wait ownership

`CancelQueue<C>` keeps the native head and spin lock together. The driver
supplies a projection of the IRP slot in the resident timer packet. The
queue owns this backpointer and DriverContext slots 0 and 1 until detach.
The two opposite attachment pointers are cleared while both are live.
Slot 0 stays readable by an already-claimed cancel routine through entry.

| Transition | Who owns completion | What happens to the packet |
|---|---|---|
| Already cancelled at submission | Dispatch caller, with no pending mark | Drop after unlock |
| Published | Undecided until cancel-slot exchange | Private timer armed before unlocking |
| Cancel routine wins first | Cancel routine, after releasing both locks | Successful timer removal returns ownership, otherwise expiry retains it |
| Match unlinks first | Only a successful cancel-slot exchange permits deferred completion | Cancel the timer or leave a detached packet to the DPC |
| Expiry unlinks first | Only a successful exchange permits timeout completion | DPC drops after unlocking |
| Cancel claimed before match or expiry unlinks | Cancel routine finds the attachment already clear and still completes | The path that detached the packet handles its cleanup |

Submission takes the private lock then the system cancel lock for the
Cancel flag and installation. A cancel routine releases the system lock
**before** acquiring the private lock. No timer call runs under the system
lock. No completion, file dereference or pool free runs under the private
lock. A `Completion` can be consumed once, either directly or by transfer
to the private FIFO. `complete_deferred` unlinks before invoking the I/O
manager and preserves the prepared status and byte count. IRQL, absence
of conflicting locks, queue lifetime through the final callback and legal
driver status remain caller obligations. Dropping a right without consuming
it would lose completion, so callers must handle every successful claim.

#### Leaf dispatch

The Null driver uses `irp::dispatch` for synchronous requests. It checks
the one-based current index against StackCount, the extent of the
contiguous frame array against Size, and the stored frame address against
the computed slot. The I/O manager must still supply a live completable
packet of the stated size. These checks cannot repair corrupt kernel state.
Only the selected union arm is read. The driver can accept a write's length
or fill a sufficiently large buffered query. Short or unsupported standard
information requests return zero bytes. Success initializes padding too.
A branded result cannot escape to a different dispatch. The adapter
completes once and returns the saved status without rereading the IRP.

Forwarding to another device, stack copying and skipping, completion
routine unwind, partial transfers, direct I/O and METHOD_NEITHER are
separate contracts. Do not apply this leaf interface to those operations.
Keep fast I/O on its independent ABI.

#### Forwarding and completion

The keyboard and mouse class drivers use `ntkrnl_sys::forward::with_lower`
for pass-through. The unsafe caller provides the live target, an initialized
packet, exclusive dispatch rights and the lower stack's completion contract.
It must have no competing cancel routine or pending obligation. The scoped
`Forward` value can produce a matching result only by consuming itself.
The caller still has a raw pointer at the ABI boundary and must respect the
transfer.

* `pass` reuses the frame. The lower call can free the packet before
  returning. Only its status comes back.
* `synchronous` requires a waitable token and a context where blocking
  permits progress. It rejects a missing or inconsistent frame before
  changing the IRP, copies the DDK prefix into the spare frame and replaces
  its control bits, callback and context. The upper registration survives.
  The private callback stops completion on success, error and cancellation.
  It signals a resident notification event as its last access, regardless
  of the pending bit. A pending return waits even if completion raced ahead.
  The wait uses the standard Executive reason, KernelMode, no alert and no
  timeout. A non-pending return requires inline completion. True hands the
  packet back even on failure. Read the actual result from IoStatus.

`IofCompleteRequest` uses `forward::unwind` for the shared stack walk.
The unsafe caller supplies an allocation of the declared size and live
callback registrations. The walker checks the contiguous frame extent,
the stored cursor and room for both final positions in the signed location
byte. It advances before calling out and clears the retired arguments
except for Argument4, which retains error history in the bottom frame.
A skipped callback propagates pending to the next active frame. An invoked
callback owns that decision and may change status for the next frame.

A callback returning `STATUS_MORE_PROCESSING_REQUIRED` may have freed the
packet. The walker stops without another load. A continuing callback must
leave the packet and cursor valid. Only `Finish` hands the packet to final
I/O processing. The last callback sees a null device and a one-past
cursor. Resuming there retires no further frames. The completed sentinel
is formed with wrapping pointer arithmetic and never dereferenced.

Compiler tests reject reuse, escape, cross-thread transfer and blocking
at dispatch level. Both Miri models exercise inline destruction, delayed
completion, status changes and stop/resume. Kani checks callback selection
and pending propagation on two modeled frames over all statuses, control
bytes and cancellation states. Guest `IoIrp` uses the real dispatch and
completion paths with a private lower driver. Arbitrary asynchronous
callback lifetimes, device removal, cancellation races and lower-driver
conformance remain native obligations. No general driver rewrite follows
from the two forwarding patterns.

#### Evidence and limits

Real-build misuse cases reject double insertion, mismatched roles,
escaping views, mutation during selection, forged byte counts and reuse
of a completion right. Host tests cover immediate free, deferred drain,
pre-cancelled requests, a delayed cancel callback, query bounds and
status publication under both Miri models. Kani checks the frame formula
with arbitrary counts, indices and sizes on the host layout and both
directions of a three-node list for every removal mask. Loom runs the
production queue after successful submission with a modeled spin lock,
atomic cancel slot and timer expiry. It checks one completion, one timer
retirement and an empty queue after joining. It does not model interrupt
priorities, the native spin machinery or the driver's lifetime at unload.

The optional `irpcheck` guest payload opens NUL, checks its read, write
and standard-information results, holds a pipe busy, observes a timeout,
cancels one of four waiters and satisfies the others. Its event signals
thread entry. Only the cancelled request is required to have actually
pended. The host models cover the exact ordering cases.

```bash
tools/payloads/irpcheck/build.sh amd64
VIBEOS_PAYLOAD=irpcheck ./vibeos-cli build --arch amd64
./vibeos-cli smoke --arch amd64 --payload irpcheck
```

### Driver name ownership and synchronous system work

`TerminatedUnicode` owns a counted name with no interior zero and a private
final zero. `TaggedPool::try_name_with` lends only the counted prefix to a
producer. Failed copies and incomplete fills return the allocation before
a caller can obtain a name. `join_name` checks the sum and byte count before
allocation. A 65,534-byte payload has a 65,536-byte allocation. The last
zero is outside the representable capacity. Ordinary `CapturedUnicode`
continues to support arbitrary counted text, including embedded zeros.

The driver service calls copy the header once and copy exactly the counted
bytes through the fault-tolerant path, even for a kernel caller. They reject
empty names, odd byte counts, counts beyond capacity and interior zeros.
The original mode and the privilege check stay at the entry point. The
capture owns the service suffix until the image path is resolved. The
unload path uses the same counted key open and typed value query as load.
An absent optional unload value or an empty image string selects the
service-based default. A missing load value still returns the query error.

`with_scratch` owns raw query storage through a callback. Query sites
check the second length against the allocation, then check header and
payload bounds before lending any text. Successful native queries must
initialize those fields. A string value may omit its trailing NUL.
Registry errors other than missing ObjectName now propagate instead of
silently selecting a generated driver name. The loader publishes both
name buffers together. The driver extension owns a nonpaged service name
and the driver object owns a paged name. Both keep TAG_IO. RegistryPath
and DriverName expose capacity equal to length, with a private terminator.
The extension includes its terminator in capacity.

A handle lookup gives initialization one `ObRef`. Only success consumes
it with `into_raw` to hand the lifetime count to the loaded driver.
Unload holds a separate lookup count until the worker finishes, including
early exits. Successful teardown returns the lifetime count explicitly.
The guard establishes liveness only. The native unload protocol still
governs device state, driver code lifetime and concurrent unload requests.
The load resource scope also pairs its critical region on every exit.

`RunToken<Passive>::join_delayed` pins the work item and notification
event on the waiting stack. The queue must deliver once, snapshot the
callback arguments before delivery and leave the item alone thereafter.
The worker moves the task out once and writes its result before signaling.
The kernel wait must keep the issuer resident and publish that result.
The wait consumes the original token. There is no cancellation or timeout.
Only the private driver command may lend the captured name or referenced
object to that worker. The system-process fast path runs inline.

Host tests exercise delivery on both sides of the wait and reject reused
tokens, elevated callers, non-Send tasks and results, escaping fill borrows
and reuse after a count transfer. Kani checks layout for any host usize
and capture for lengths from zero through three units with a symbolic fill
value, allocation refusal and partial copy failure. The reference proof
also checks transfer to a modeled native owner. Queue scheduling and
dispatcher ordering are native assumptions, outside those proofs.

### Proof boundary

The stable host tests run the resource models on every tooling check.
Kani additionally explores symbolic inputs. It checks descriptor shape
for arbitrary 16-bit counts and host addresses without dereferencing
those addresses. The reference model covers a borrowed base count,
optional adoption, acquisition, replacement, aliasing and early returns.
The copy model checks four arbitrary UTF-16 units, capacities through nine
bytes, allocation failure, tag pairing, zeroed spare units, the untouched
tail and either drop or foreign transfer. Counts are checked while held
and at exit. The box model uses an arbitrary 64-bit payload, checks mutation
and moves, and records destructor and free order for explicit and scope
drop. It also checks zero size, exhaustion and rejection of a misaligned
block with 16 untouched bytes. Both allocation outcomes that return storage
check the exact address passed to free. Kani models these operations
sequentially. These bounded proofs assume the allocator and reference
callbacks meet their contracts.
They do not verify the kernel allocator, synchronization, object layout or
the behavior of foreign consumers.

The spin model imports the shipping `guards.rs` and `token.rs` against
sequential KE callbacks. For either entry level, either early or normal
return and an arbitrary 32-bit payload, it checks the held word, raised
level, exact release address, restored level and a second acquisition.
It assumes the native lock supplies mutual exclusion and memory ordering.
Neither that protocol nor interrupt delivery is modeled. Use an
interleaving model when implementing a synchronization protocol in Rust.

The native scope models also import the shipping lock adapters. The
callbacks check mode, lock and queue node identity, single release,
restored IRQL and nested APC disable counts. Both resource modes exercise
success and failure, with and without waiting. Compile-fail clients check
the token borrow in all six callbacks and reject unsupported contexts.
These tests model callback contracts sequentially. They assume NT
implements the actual exclusion, queueing and scheduling protocols.

## Evidence and rollout

### Definition of done for a safety pilot

1. Link and run valid clients on stable. Compile invalid clients and check
   for the intended diagnostic codes.
2. Exercise the production abstraction with host callbacks under both Miri
   aliasing models. Cover successful use, early return and cleanup failures.
3. Model the critical invariant. Report the proof bounds, assumptions and
   result. Use Kani for sequential properties. When the abstraction owns a
   concurrency protocol, also test the relevant interleavings. Record any
   obligations that remain outside the model.
4. Migrate a real caller and verify the kernel change through the isolated
   three-architecture gate. Record which caller obligations disappeared.

### Host checks

Set up Miri once per host user, and repeat when the separate `.rust-miri`
pin changes. This step needs network access on a fresh host. It prepares
the interpreter's standard library before the offline checks run.

```sh
pin=$(cat .rust-miri)
rustup toolchain install "$pin" --profile minimal --component miri,rust-src
rustup run "$pin" cargo miri setup
./vibeos-cli check-tooling
```

The `rust:kernel-safety-miri-stacked` and `rust:kernel-safety-miri-tree`
stages run the library tests on every tooling run with tests enabled.
The pinned interpreter defaults to Stacked Borrows. The second stage sets
`-Zmiri-tree-borrows`. Recheck the default when updating the pin. Both
stages must pass. Both models are experimental. Investigate discrepancies
against the Rust contracts and save a regression test for the failing path.
Miri sees only executed host paths, including our mock callbacks. Kernel
allocator behavior, IRQL and interrupt delivery still need separate review.

`./vibeos-cli check-tooling` runs the crate's unit tests and the explicit
`misuse` integration target on stable in the `rust:kernel-safety` stage.
`--no-tests` skips the stable tests, Miri and Kani. The misuse clients
invoke the host compiler, so only the library tests run under Miri.
To run the stable tests directly and check the Object Manager's
name policy on the host, use the following commands from the checkout root.

```sh
cargo test --locked --offline --manifest-path sdk/lib/rust/Cargo.toml -p kernel-safety
rustc --edition=2021 --test sdk/lib/rust/ob-rust/src/type_name.rs -o .cache/type-name-test
.cache/type-name-test
```

Kani 0.68.0 runs separately from the pinned kernel compiler. After
`cargo install --locked kani-verifier --version 0.68.0` and `cargo kani setup`,
enable the additional `rust:kernel-safety-kani` stage with
`VIBEOS_KANI=1 ./vibeos-cli check-tooling`. It requires the verifier on
PATH. To run only the proofs, use the command below.

```sh
CARGO_NET_OFFLINE=true cargo kani --lib --manifest-path sdk/lib/rust/Cargo.toml \
    -p kernel-safety --target-dir "$PWD/.cache/kernel-safety/kani-target" --output-format terse
```

The misuse test links and runs positive controls, then demands the expected
diagnostics for calling without unsafe, writing through the view, saving the
borrow and returning it. It also rejects moving an owner twice, crossing
threads, dropping a borrowed box, mutating through a shared borrow and
transferring or dropping a borrowed name. Test the boot path on all three
architectures through the full gate. Submit the pilot alone.

Review each expansion by recording what was checked, who owns the storage,
where the borrow ends, what calls can invalidate it and which operations
remain unsafe. Count calls across wrappers and explicit blocks. Changing a
spelling or hiding a store in a closure supplies no new guarantee. The
kernel-safety baseline includes tests. The ownership pilot adds six
production contracts or blocks (adopt, acquire, object release, capture,
slice access and pool release) and nine in the host models. The caller
crate needs no increase. Review these changes alongside the eliminated
manual releases and raw copies. The pool pilot raises the library baseline
from 20 to 28. Five new sites handle allocation, initialization, shared and
exclusive borrowing and destruction. Three are in the box model. The
Object Manager baseline stays unchanged. The spin pilot changes the
library baseline from 28 to 34 with one production method and five
model sites. Four manual acquisition/release pairs and two mutable
statics disappear from the Object Manager. Its baseline remains 215.
Review the two unsafe trait implementations separately. The counter
omits both the lock's `Sync` contract and the slot's `Send` contract.

The native scopes raise the `ntkrnl-sys` baseline from 26,534 to 26,541
for six unsafe entry points and one critical-region block. The
`kernel-safety` increase from 34 to 38 is confined to host models.
The Executive, I/O Manager and Object Manager baselines stay unchanged.

The intrusive and driver pilots add 24 native adapter sites, three
private retirement-stack sites and one in NPFS. Null loses two. Host
models add 17 in kernel-safety and five in kernel-safety-loom. This is
a net increase of 26 production sites relative to 57c23fda0bb. Review
the unsafe trait and its implementations separately. The safety gains
are specific to the ownership transfers and scope restrictions above.

Keep the SMP memory-corruption investigation separate. Before applying
these list operations elsewhere, establish the complete lock, membership
and reclamation protocol. Keep lock conversions, owner transfer, split
acquire/release across calls and at-DPC-only variants separate from these
scoped pilots. Each needs its own protocol and misuse tests before
mechanical expansion.

### Reviewing adoption by source location

For a two-commit comparison of modified files, see the
[adoption dashboard](unsafe-reduction-plan.md#adoption-dashboard).
The JSON comparison includes both file lists and call sites.

Use the same list of shipping callers before and after a migration. For
example, from the repository root run

```sh
tools/codegen unsafe-census --adoption \
  sdk/lib/rust/ex-rust/src/keyedevt.rs \
  sdk/lib/rust/ps-rust/src/security.rs > /tmp/ownership-sites.json
jq '.counts' /tmp/ownership-sites.json
jq '.sites[] | select(.operation == "typed.object")' /tmp/ownership-sites.json
```

This reports selected direct call spellings, including their enclosing
function, one-based line and byte column. Inspect the sites when names
overlap across crates. Keep native cleanup counts separate from owner
counts. A single owner may retire several cleanup paths. A callback that
still calls the native leave primitive will register both calls. Check
when ownership transfers, what can still fail and where the release runs.

Count both handwritten ABI bodies when both exist. A shared
`fastcall_fn!` body appears once. The scan skips other macro input and
common test and proof items. It cannot resolve aliases, expand cfgs or
identify every adapter. Pass caller files explicitly to exclude bindings,
host models and the implementations of the abstractions. A parse failure
stops the report. The output supports review and carries no pass threshold.

### Registry component storage

A key cache entry and its hive cell can use different representations
of the same text. Read the compression bit on the source being copied.
For compressed names each byte becomes one UTF-16 unit. For packed,
uncompressed names each pair of little-endian bytes becomes one unit.
Reserve one additional unit per component for the leading separator.

`CmpConstructName` measures the whole name in checked USHORT bytes and
fills a private allocation backwards in units. A slot must fit the
remaining prefix and have the same expanded length as the cache entry.
Only initialized, complete names get a published length. WoW64 view
selection borrows the parent only to choose a suffix of the fixed root.
It scans the captured remainder before allocating the redirected name.

Kani checks the slot arithmetic for both encodings, including refusal of
odd uncompressed lengths and overflow. Miri exercises actual packing
and the component boundary rules. Registry locking, hive cell validity
and cache lifetime remain native obligations.

### Further adoption reviews

- Review the thread impersonation read in `PsReferenceEffectiveToken`
  against the writer's thread lock before migrating the remaining lock.
- Establish how live serial I/O is serialized with the ISR and DPC before
  extending the startup bank to control requests. The remove lock alone
  only prevents removal.
- Verify device references and initialization at filter detach and VCB
  lifetime at FAT verification before transferring their worker packets.
  Require an independent argument for any requeued APC, periodic timer,
  embedded work item or shared cancellation context.
- Continue to review PFN, working-set and TLB changes individually. Scope
  adoption counts cannot establish the validity of a remote mapping.

### Direct loader critical sections

In ntdll, use `enter_loader_section` for a local blocking entry into
`LdrpLoaderLock`. It saves the section pointer once. Each normal return
from RTL entry owns one recursion level. Pass the initialization snapshot
only where the native routine skips entry during serialized startup.
Re-reading that flag after a callback cannot tell us who acquired a lock.
The separate cookie API still needs its exact cookie and unlock flags.
Leave exported split lock and unlock calls paired by their caller.

Keep the guard outside the SEH handler and release it at the original
boundary. For example, thread shutdown frees loader TLS under the lock
and processes expansion slots and FLS after unlocking. Rust destruction
does not cover a nonlocal transfer across the guard. The nested model
checks ownership and recursion depth on Rust returns. It assumes RTL
implements the lock and does not model native SEH or thread scheduling.

## Kernel handle ownership at passive level

`KernelHandles<P>::open` binds a native opener to a classifier, an IRQL reader
and a close routine. The I/O binding fixes `P` to `RunToken<Passive>`. It checks
the native kernel tag and excludes null and pseudo handles. These checks cannot
prove ownership. The unsafe caller must obtain a fresh, closable kernel-table
handle and keep native code from closing or protecting it behind the owner's back.

`OwnedKernelHandle` holds a shared token borrow. Other opens can coexist, but a
typed raise or spin acquisition needs that same token exclusively. Neither the
token nor the owner may cross threads. Untyped code can still change IRQL, so
debug builds read the real level before opening and again before closing.
The owner ignores the cleanup status and exposes no object reference.

Host tests and the Kani model check status preservation and exactly one close
across open failure, early return, normal exit and transfer to a modeled recipient.
Compile-fail cases check levels, token exclusion, thread transfer and moves.
The model assumes correct native classification and close semantics.

## One-shot caller buffers

`UserBuffers` binds a pair of native checked copy routines. The unsafe entry
supplies the live request context and the ABI's alignment policy. In win32k,
`copy::CALLER` uses the existing byte-aligned `_MmCopyFromCaller` and
`_MmCopyToCaller`. Both check the range and guard the actual transfer.

Each scope issues one non-transferable descriptor. `UserPtr` carries one integer
and `UserSlice` checks the count against both signed pointer offsets and the
native 32-bit byte count. Only padding-free integers are accepted. Decode
structures from their fields. Neither direction borrows foreign memory.
The destination of a capture stays `MaybeUninit` until a complete copy succeeds.
A write can partially reach the caller on error. A single copy does not make
concurrent changes atomic or prevent another unsafe entry from reading again.

Compile-fail tests cover data types, reuse, escape and thread transfer. Host
tests model partial copies and check exact kernel lengths. The Kani proof
checks count conversion against wide multiplication. The native fault handler,
address-space selection and probe policy remain kernel obligations.
