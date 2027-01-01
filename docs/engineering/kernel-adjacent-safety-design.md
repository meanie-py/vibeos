# Kernel-adjacent Rust safety pilots

These pilots establish contracts for narrow paths. Native entry points still
supply valid objects, the right thread context and the relevant locks. The
host tests include production modules directly. See the
[kernel safety design](kernel-safety-design.md) for the verification commands.

## USER callouts and GDI objects

In `IntDispatchMessage`, `with_window` holds a USER reference in a stable
stack entry on the GUI thread's rundown list. Re-entry can destroy the
window, invalidate the HWND or assign the handle to another object. The
reference preserves storage only. Before a second call after a server
procedure, and before resuming paint, look up the original HWND under
USER, check the type and destruction state, then compare object identity.
A raw result expires at the next callout. Nested native references must
balance before returning.

`outside_user` pairs release with exclusive re-entry and restoration of
the previous TEB callback record. Save opaque fields through the protected
copy path. Only the original kernel lengths govern return capture. Reject a
short reply and copy just the result and trailing data while still on the
return path. Incoming packed message ownership and the lifetime of the
destination remain the dispatcher's responsibility. On non-returning
thread exit, native rundown drains callback allocations and references.

`call_and_probe_callback_reply` owns both raw output parameters. It binds
the native protected reader to a thread-local, single-use `CallbackReply`.
Window procedures accept a prefix of an extended return. Their destination
starts at `Result` and the copy ends at the original kernel length. IME
layout requires an exact return and copies the whole record once. Only a
successful flag publishes the opaque record after USER re-entry. A failed
copy can write part of a private destination, which the caller discards.
One copy gives a stable kernel value once complete. It cannot guarantee
that user memory was unchanged during the copy.

`ByteLen` proves arithmetic bounds only. Native storage validity, callback
identity, execution context and the reader's fault handling remain obligations
of the unsafe adapters. Kani checks length acceptance and suffix arithmetic.
Compiler tests reject a second copy, escape, cross-thread transfer, fabrication
of a byte extent and use of a pool buffer after handoff.

`LocalOwner` pairs one thread-local acquisition with its matching release
and exposes no Rust reference. The background-mode and color getters use
a locked DC. The DIB transfer owns the temporary bitmap and two shared
surface references. Drop both references before deleting the bitmap.
The same ordering applies when only one acquisition succeeds.

Compiler tests reject cross-thread transfer, double use and unchecked
ticket use. Miri exercises nested restoration, stale identity and partial
acquisition. Kani checks callback sizes and reply bounds. Loom models
destruction by a competing thread under a substitute USER mutex. It
assumes the native reference list and USER lock implement their contracts.

## Cache pins and filesystem fast I/O

A raised status can bypass Rust destructors. In `cc-rust`, `try_resident`
catches the status before handing it to `with_resident_bcb`. A hit publishes
one acquired reference. Both a miss and a raise run the matching rollback
and clear both outputs before a possible re-raise. Pinning rolls back with
`CcUnpinData`, mapping with `CcpDereferenceBcb`. The caller must supply live
BCB and VACB references, writable outputs and a permitted wait policy.

The three CDFS fast information queries keep `FastQuery` in the caller's
native SEH state. It remembers the exact resource that was acquired before
the visitor can fault. The finally callback releases that resource, if held,
then leaves the critical region. File dispatch must keep the FCB alive.
Keep captures free of destructors and release on the entering thread.

Kani varies the residency result and resource acquisition. Host tests
exercise the same policy with callbacks. SEH delivery, actual resource
ownership and legality of a wait remain native obligations.

## NDIS buffer and list ownership

* `NdisCopyBuffer` uses `build_partial` to reject ranges outside the source
  descriptor and resolve length zero to the entire suffix before allocating
  PFN storage. Allocation and initialization use the same length. The source
  pages must remain locked until the partial MDL is retired.
* The NDIS 6 send shim adopts the combined NB/NBL block. It consumes
  `SendList` before calling the miniport, which may complete inline.
  Completion adopts each returned allocation once, saves its successor
  and packet status, and retires the block before calling the protocol.
  The original packet owns the MDLs throughout. A miniport must return
  each submitted list once, with a finite, valid chain.
* The receive shim finishes synchronous lookahead and indication completion
  before returning the intact chain. With RESOURCES the miniport already
  owns it. Adapter lifetime and callback registration remain native.

The misuse test rejects a second handoff. Kani checks partial descriptor
lengths, allocation failure, synchronous send retirement and receive return
policy. These checks assume correct delivery by the miniport.

## Storage requests and USB transfers

* SCSI port's `SensePacket` keeps the secondary SRB and original request
  pointer in one allocation with compile-time layout checks. `dispatch`
  releases a partial allocation before reporting failure. Both allocation
  failures complete the original request and honor its queue-freeze policy.
  Only a fully constructed pair reaches the lower call, which may complete
  inline. The original sense buffer stays live through completion.
* `MdlSlot` couples a USB transfer's MDL to its port-ownership bit. Only
  port-created MDLs are detached and freed. Handle failed setup before
  returning the URB and handle queued transfers after the final DMA flush.
  A pending return never inspects the URB again. The port requires exclusive
  setup or completion rights and a nonpaged buffer for the transfer.

Retire the sense MDL before completing the original request. Its owner can
release the buffer during completion. Kani checks submission and rollback
on allocation failures and the ownership bit across repeated USB cleanup.
The host models assume the native completion and DMA ordering contracts.

## LPC and ALPC flat messages

`NtRequestPort` and `NtReplyPort` capture a single fault-protected
`PORT_MESSAGE` header in the caller's mode. Validate signed lengths,
address extent, port limit and the actual lookaside allocation before
copying the payload. The bounded value is consumed by the copy. Copy
only declared data, clear the remainder through both the logical end
and the DWORD-rounded copy end, and discard a failed destination before
publication. No caller slice escapes and the two reads need no atomic
snapshot of the source. A successful copy can still contain arbitrary data.

Host tests and Kani exercise both 24-byte and 40-byte header layouts,
including fault outcomes and padding. The misuse test rejects copying
the same bounded capture twice. This is the shared flat envelope only.
`NtAlpcSendWaitReceivePort` remains a stub in the export specifications.
A future ALPC implementation needs its own attribute, handle and section
policies. Data-info arrays and the other LPC entry points remain separate.

## Native loader, heap and guest calls

- `LdrGetDllHandleEx` uses a thread-bound guard for a successful blocking
  loader-lock acquisition. Initialization bypasses acquisition. A process
  heap owner remembers the original allocation and heap even when a native
  string descriptor changes. It frees the temporary name before unlocking.
  The lookup no longer reads a terminator beyond a counted name or wraps the
  byte count for the terminator. Normal Rust exits run cleanup. Nonlocal SEH
  transfers still require native handling.
- The WoW64 `NtWaitForMultipleObjects` thunk validates the entire array extent
  in 32-bit guest space, captures each unaligned word once, and sign-extends
  handles while zero-extending addresses. Guest memory must remain readable
  during capture. Bounds checks cannot establish that condition.

The misuse suite rejects sending either owner to another thread. Kani
models cleanup order and checks name capacity, guest extent and sign
extension. Native fault handling and lock internals remain outside it.

## HAL interrupt and DMA ownership

- Both APIC clock IPI handlers scope the returning service between accepted
  begin and end, retaining the interrupted IRQL. A spurious begin already
  acknowledged the interrupt. Keep the nonreturning i386 trap exit outside
  that scope. The native backend owns CPU affinity, interrupt masking,
  hardware acknowledgement and the lifetime of the trap frame.
- ARM64 common buffers pair contiguous storage with one requester and physical
  range. Allocation transfers both duties to the driver. The driver must
  quiesce DMA, preserve the adapter and domain, and return the exact tuple
  once. Table exhaustion unwinds only the prefix actually mapped. Failed
  private revocation logs and retains storage to prevent reuse. This assumes
  correct hardware completion reporting, and device quiescence on the shared
  identity map. Scatter/gather and MapTransfer retain their existing policy.

Host tests and Kani exercise interrupt acceptance and the DMA ownership
transitions with modeled native callbacks. Neither simulates hardware
delivery, page table writes or SMMU completion.
