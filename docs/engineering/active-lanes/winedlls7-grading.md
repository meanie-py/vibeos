# winedlls7: combase / uiautomationcore / mscoree / atl port + cohab-flip grading

Lane `winedlls7` (worktree `vibeos-winedlls7`, from master e4e4c948235, with `winedlls4` merged
and winedlls5's rustconv fixes taken as bb74e54d64e) ports four Wine DLLs to Rust
(`sdk/lib/rust/<m>-rust`) with `rustconv port` (Haiku, sealed facts/calls/wide). It grades
mscoree and atl against Wine's winetests run on each module's own pre-flip C (`<m>_c`, c_oracle),
the same shape winedlls4 used. Grading record: `~/vibeos-rust-staging/winedlls7-grades/`.

## Scope decision (coordinator, 2026-12-10)

- **mscoree, atl**: full loop: port, flip, smoke x3, grade. That includes Wine's **fusion**
  suite, which reaches fusion.dll only through mscoree's `LoadLibraryShim`.
- **combase, uiautomationcore**: translate only. The crates must cargo-check clean on all 3
  arches, are NOT linked by any cargo cell, and are NOT enabled in the image. Both modules are
  unbuilt by owner decision (upstream-sync-merge-decisions.md, row 9): combase.c externs
  `Ole32DllGetClassObject` / `DestroyRunningObjectTable`, which exist only after the COM split,
  and our ole32 is monolithic Rust. uiautomationcore imports combase. ole32.spec is not touched.

## RESUME HERE

In progress: i386 base build.

## Spend (Haiku 5.5)

| module | floor (estimate) | cap | pass 1 | re-buy | total |
|---|---|---|---|---|---|

## Owed

- combase: translated, unbuilt by owner decision. Grading needs the COM-split decision
  (`Ole32DllGetClassObject` / `DestroyRunningObjectTable`); see upstream-sync-merge-decisions.md
  row 9.
- uiautomationcore: the same (it imports combase).
