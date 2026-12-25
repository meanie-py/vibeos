# Export trampolines and native Rust calls

**Status (2026-12-20):** the EngMulDiv pilot and its generator are on master (`d6554669ee8`). Nothing has been
converted since. Owner: none. **Next:** meet "Expansion criteria" below.
[`kernel-rust-seams-design.md`](kernel-rust-seams-design.md) held the rollout until the i386 kernel retired; it was deleted on 2026-12-24 (`cf86ca76914`).

Keep the Windows symbol as a small generated adapter. Give Rust callers in
the same link unit a typed native function. Convert the provider and all
direct internal callers in one change. A callback slot still needs its ABI
function pointer. An import from a different image still needs an import.

## Count the right thing

The [July scoping note](archive/warnings-burndown-plan.md#2026-07-25--orphaned-modules-gated-two-tier-2-trampoline-shortcuts-closed-as-dead-ends)
records 24,823 no_mangle sites in its Tier 2 section. At
`ea10731ac0b` this deliberately simple inventory reports 51,147 matching lines,
2,808 under win32k-rust alone.

~~~sh
git grep -h -E '^[[:blank:]]*#\[no_mangle\]' ea10731ac0b -- 'sdk/lib/rust/*/src/*.rs' | wc -l
~~~

This includes data, local shims, macros and mutually exclusive cfg variants.
It can miss attributes on the same line as another attribute. Do not compare
that number to a count of PE exports or infer a growth rate. For rollout,
measure distinct (image, arch, external name or ordinal) entries, resolved
providers, converted native call edges and unresolved uses separately.

## Resolve ownership before generating a signature

1. Join the actual link inputs, active Cargo features and target triple to the
   image's export table. Reuse the object and archive ordering logic in
   `tools/vibeos-codegen/src/export_census.rs`. Resolve aliases, ordinal-only
   entries, forwards and architecture guards before matching C names. Keep the
   winning object, decorated name and source location as evidence. Stop on
   multiple plausible providers. Skip stubs and forwards.
2. For a real export, take the full type from the target's C declaration,
   cross-check its calling convention and argument classes against the owning
   spec and generated bindings. A spec's long alone does not establish signedness.
   For callbacks consult the owning typedef and assignment. For a local shim
   use its local contract. Require layout, pointer depth, signedness, return
   convention and cfg agreement per target. Block unexplained disagreements.
3. Classify each use as a direct internal call, cross-image import, callback,
   address comparison, assembly reference or unresolved. Generate a thin
   adapter and any necessary foreign declarations from the same resolved
   signature. Move direct calls to the native path, correcting their arguments
   and return types in the same batch. Keep ABI addresses at indirect uses.
   Reject unresolved macro expansions, casts that hide a mismatch, unknown
   ownership and unsupported conventions. Type-check each cfg before landing.
4. Keep pointer validation, lifetime and IRQL preconditions explicit. A
   trampoline is no evidence that the body can be safe. Defer variadics,
   naked functions, custom sections and aggregate returns until their own
   lowering and binary tests exist. See [kernel Rust idioms](kernel-rust-idioms-design.md).

Two historical failures determine the order. A definition can itself have the
wrong convention. The old BusLogic callback example now uses system in
`buslogic-rust/src/BusLogic958.rs`. Preserve the typedef check. Conversely,
`cdrom-rust/src/ddk_shims.rs` defines a local C InterlockedCompareExchange.
Applying the i386 kernel fastcall spec to that name would direct the checker
at the wrong contract. Never bulk-apply a mismatch list.

## Pilot — win32k!EngMulDiv

The kernel branch of `sdk/include/psdk/winddi.h` declares an APIENTRY function
returning INT with three input INTs. The user-mode branch aliases MulDiv.
`win32ss/win32k.spec` selects stdcall. All three win32k-sys bindings agree.
Before the change, llvm-readobj and llvm-nm on each locally built win32k.sys
showed ordinal 99 and the following definition at the image base plus export RVA.

| Target | COFF symbol | Before RVA |
|---|---|---|
| i386 | `_EngMulDiv@12` | 0x262e0 |
| amd64 | EngMulDiv | 0x3cd70 |
| arm64 | EngMulDiv | 0x391b0 |

The pilot uses a reviewed, single-symbol allowlist. `tools/codegen trampoline --write`
regenerates only the marked adapter in math.rs. `tools/codegen trampoline --check`
checks the header guard, scalar contract, spec, bindings, generated region and
remaining explicit identifier uses in the crate. The source scan cannot resolve
link_name strings, macro expansion or link order. Review ownership and verify
the final PE separately. The narrow grammar deliberately rejects novel inputs.

The 17 calls in coord (6), desktop (2), floatobj (1), path (6) and scrollbar (2)
now use `crate::math::eng_mul_div`. Remove the redundant i386 declaration and
the disambiguating import together. Multiplication, divide-by-zero saturation,
rounding, clamping and the old INT_MIN release-mode wrap are preserved.
Changing those edge semantics requires a separate oracle and review.

~~~sh
tools/codegen trampoline --check
rustc --edition 2021 --test sdk/lib/rust/win32k-rust/tests/math_host.rs -o /tmp/math-test
/tmp/math-test
for arch in i386 amd64 arm64; do
    image="build-$arch/win32ss/win32k.sys"
    llvm-readobj-18 --coff-exports "$image" | grep -B1 -A1 'Name: EngMulDiv$'
    llvm-nm-18 "$image" | grep EngMulDiv
done
~~~

Require the same ordinal, exported spelling, calling convention and argument
widths. RVAs may move. Compare boundary behavior and run source checks and
desktop smokes on all three targets. For rollback keep the native Rust logic
and repair the adapter or call edge. Do not restore handwritten declarations
as a second authority.

## Expansion criteria

Before another crate, replace the pilot's exact header matcher with target
preprocessing and typed declarations, persist the provider evidence and add
negative fixtures for local shims, callback conventions and architecture-only
exports. Generate a dry-run diff with unclassified uses listed per image.
Start with small scalar leaf functions in an idle crate. Require zero unresolved
uses in the selected set and no new lint baselines. Coordinate changes to shared
bindings with the translation lanes before touching those files.
