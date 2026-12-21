# Securing user memory: `MmSecureVirtualMemory`

Status: proposed, not started (rechecked 2026-12-20). Based on reading master `af42ac4e654`. Nothing has been built for it yet.
Owner: none.

## What the functions do

A driver calls `MmSecureVirtualMemory(Address, Size, ProbeMode)` on a range of user memory in the current process. Until it calls
`MmUnsecureVirtualMemory` with the handle it got back, the process can't free that range or give it less access than `ProbeMode` asks for
(`PAGE_READWRITE` or `PAGE_READONLY`). On failure the function returns NULL.

It does not lock pages in memory, and it does not stop the contents changing. Microsoft tells drivers to keep their exception handling around
each access, because paging can still fail
([Microsoft Learn](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/ntddk/nf-ntddk-mmsecurevirtualmemory)). Our callers should do
the same with the fault-safe copy functions.

## What we have

- The two functions: `sdk/lib/rust/ntoskrnl-rust/src/ARM3/virtual.rs:2248` and `:2258`.
- The data: private regions are allocated as `MMVAD_LONG`, which has room for one secured range (`u3.Secured`). The flags are `NoChange`,
  `OneSecured`, `MultipleSecured` and `ReadOnly`.
- Part of the enforcement: the PEB and TEB are created already secured (`ARM3/procsup.rs`), and `MiCheckSecuredVad` (`ARM3/vadnode.rs:660`)
  decides whether a change is allowed.
- `EngSecureMem` in win32k checks the range and returns a fixed value, without calling the memory manager. This is copied from the C.

## Stage 1: one private region

1. `MmSecureVirtualMemory` checks the range, locks the address space and finds the region. It accepts the range only if it lies inside one
   private region, every page in it is committed or reserved with suitable access, and the region has no secured range yet. It records the
   range, sets `NoChange` and `OneSecured`, and returns a handle.
2. `MmUnsecureVirtualMemory` finds the region again under the lock, checks that it matches the handle, and clears the same state. An unknown
   handle is ignored.
3. Every way of changing a region goes through `MiCheckSecuredVad`: free, decommit, change protection, and commit again with another
   protection. The check must cover protection modifiers as well as the basic access.
4. The check applies to the secured range. Today, freeing any part of a `NoChange` region is refused. That suits the PEB and TEB, but a driver may
   secure a few pages of a large heap region, and the rest must stay usable.
5. When a partial free splits a region, the secured range has to stay with the correct half.

Return NULL for anything outside the simple case, so a caller never believes it has a guarantee that it doesn't have.

## Stage 2: GDI shared sections

`GdiPoolAllocateSection` (`win32k-rust/src/gdipool.rs`) reserves the 64 KB sections that hold the attributes GDI shares with user mode. It
commits pages in them later. Secure each section when it is reserved and keep the handle in the section. Unsecure it in
`GdiPoolDeleteSection`, before the free.

## Later, when something needs it

- Several secured ranges in one region (`MultipleSecured`, a list in `u3.List`). `MiCheckSecuredVad` has no support for it.
- Read-only secured ranges (`ReadOnly`), needed for `PAGE_READONLY`.
- Mapped sections, not only private memory.
- `EngSecureMem` and `EngSecureMemForRead` calling the real function. Some callers may pass kernel memory, so check each of them first.
- `MmSecureVirtualMemoryEx`, which Windows 10 drivers can import. The spec file lists it as a stub.

## Things to settle first

- **The handle.** Use a value that can be checked under the lock, such as the region's address for a single range. Don't trust it
  without looking the region up again.
- **Process exit.** Teardown must remove a secured region that nobody unsecured. The PEB already goes through this path.
- **Address space clones.** Decide whether a secured range is inherited. I did not read that path.
- **Commit after reserve.** GDI needs it, so stage 1 must allow a commit that keeps the promised access.

## Tests

Add a kernel-mode test that secures part of a user region, then, from user mode, tries to:

- free it, decommit it, and reduce its access, each of which must fail;
- change and free pages outside the secured range, which must work;
- do all of these again after unsecuring, which must work.

Also test a range that crosses two regions, a second secure on the same region, and a process that exits with a range still secured. For stage 2,
run the GDI tests and check that sections are still freed. Run on amd64 and arm64.
