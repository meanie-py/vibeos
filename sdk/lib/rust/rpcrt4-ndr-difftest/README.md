# rpcrt4-ndr-difftest

rpcrt4-rust's NDR engine (`rpcrt4-rust/src/rpcrt4/ndr_marshall.rs`, compiled unmodified via
`#[path]`) against the genuine Wine C it was translated from (`dll/win32/rpcrt4/ndr_marshall.c`),
on the host. `rpcrt4-ndr32-difftest` runs the same harness (shared `build.rs`, `src/lib.rs`,
`csrc/`, `tests/diff.rs`) in a 32-bit process, where widl actually emits this format.

## What it grades

An FC_PSTRUCT whose unique pointer leads to an FC_CARRAY of structs carrying **two** embedded
pointers each, described by an FC_PP pointer layout with FC_VARIABLE_REPEAT. That is
`LSAPR_REFERENCED_DOMAIN_LIST` -> `LSAPR_TRUST_INFORMATION[]` as widl writes it for i386
(`build-i386/dll/win32/advapi32/lsa_c.c`, type offsets 1344/1386). On 64-bit widl uses
FC_BOGUS_STRUCT for the same type, so in the OS this path is i386-only; the harness still runs
it on x86_64, with the format built from `offsetof` for that layout, because both engines
execute the walk the format spells.

Each case runs BufferSize, Marshall, MemorySize, Unmarshall and Free through both engines and
diffs a text report: the wire bytes, the memory size and the bytes consumed, the unmarshalled
tree (every pointer classified as null / into the wire buffer / into a tracked allocation /
WILD, and dereferenced only when it is not wild), the frees, and any RpcRaiseException status.
104 cases: client and server, fMustAlloc 0 and 1, 0-7 elements, five null patterns, and a
null array pointer.

## Sensitivity (run every time)

`build.rs` also emits a second copy of ndr_marshall.rs in which each of the five FC_PP repeat
loops (`EmbeddedPointer{Marshall,Unmarshall,BufferSize,MemorySize,Free}`) steps its per-element
pointer counter by `step(k)`: 1, or 8 for the selected site. A mutant that no case tells apart
from the C fails the harness, as does the unmutated copy disagreeing with the C.

| Mutant (`u += 8`) | killed, 64-bit | killed, 32-bit |
|---|---|---|
| 1 EmbeddedPointerMarshall | 48/104 | 48/104 |
| 2 EmbeddedPointerUnmarshall (the shipped bug) | 48/104 | 48/104 |
| 3 EmbeddedPointerBufferSize | 48/104 | 48/104 |
| 4 EmbeddedPointerMemorySize | 16/104 | 16/104 |
| 5 EmbeddedPointerFree | 24/104 | 24/104 |

Mutant 2 is what shipped: rpcrt4-rust's EmbeddedPointerUnmarshall had `u += 8` where Wine has
`u++, info += 8`, so only the first pointer of each element was unmarshalled, and on i386
`LsaLookupNames` / `LookupAccountNameW` failed with 1783 (RPC_X_BAD_STUB_DATA).

## Mechanics

- Types: `build.rs` copies the items ndr_marshall.rs names, transitively and verbatim, in the
  crate's own resolution order (prelude.rs `pub const`s, then the rpcrt4 island, then the
  ntdll-sys island), restating only the LLP64 base widths. Prelude macros and the
  `ComputeConformance`/`ComputeVariance` inlines are cut verbatim from prelude.rs.
- The C is compiled under difftest-contract's host profile with THIS worktree's generated
  headers (`build-amd64` / `build-i386`; it hard-fails if missing). Its globals are renamed
  `c_*` with objcopy so it links beside the Rust `#[no_mangle]` exports.
- `csrc/env.c` is shared by both sides: RpcRaiseException longjmps back to the stage (no frame
  on either side owns a destructor); context handles, full pointers and interface pointers
  abort if reached.

`DIAG=1` prints every report.
