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
