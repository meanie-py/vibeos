# rustconv defect root causes: commits since 2026-11-01

Corpus: `git log origin/master --no-merges --since=2026-11-01 -- tools/rustconv/rustconv` in vibeos-fatal, which returns **88 commits**. `17b94b3edf1` has the same patch-id as `d3df2505ec3` (a duplicate landing), so there are **87 unique** commits. I read every body and diffstat.

**How I counted.** Most bodies fix several unrelated defects, so a single label per commit would hide most of them. I tallied at the **defect level** instead: one row per distinct defect a body describes. That gives **176 defects across 78 commits**. The other 9 unique commits are style-only or pure features. The per-defect list is in `/tmp/claude-1000/s/839683770007/scratchpad/defects.tsv`, with columns sha, category, origin, multi, and a one-line description. Every count below was computed from that file with `cut | sort | uniq -c`.

**Origin codes**
- `D`: the deterministic code produced the wrong answer.
- `L`: the LLM produced the wrong answer.
- `LD`: the LLM's output was wrong because deterministic code gave it a wrong or missing input. For example, an unlowered C++ construct led the model to invent a call.
- `U`: the body does not say where the wrong answer came from.
- `C`: the C source or headers themselves.

**Multi-place (`Y`)**: the body shows a fact that another module or stage had already computed, re-derived here, with the two disagreeing.

## Per-commit table

Type: **fix**, **feat**, **refac** (refactor or style), or **mixed** (fix plus feature). The category column holds my label for the primary defect. "+n" means the commit has n more defect rows in defects.tsv.

| sha | type | defect (primary) | root-cause category | origin | multi-place? | cost stated |
|---|---|---|---|---|---|---|
| 57280ca8fca | refac | ruff format | - | - | - | check-tooling fail |
| 37cf8023b13 | fix | placement-new pattern `void *(..)` missed `PVOID` spelling; 7 placements unlowered | PARSE | D | no | unclear |
| 977402e8fa7 | refac | lint opt-out markers | - | - | - | - |
| f58a6fbd9f4 | mixed | placement new / `&C::m` unlowered; model invented `new(ptr)` and invented fn names | CPPMODEL | LD | no | banks hand-fixed, not re-bought |
| 3ad7869b299 | mixed | island-aliased prelude name counted as "provided", so the header dropped out and came back on each re-derive; +1 | ISLAND | D | yes: profile_derive vs prelude's `// island enum` alias | unclear |
| 07fa684bd5f | fix | bare `--target winspool` resolved to a nonexistent dir, so the dropped-export gate was silently empty | BUILDGRAPH | D | yes: `__main__.resolve_target` vs `port`'s `name:<dir>` | none lost (audit) |
| 3d9f0db80b2 | mixed | `_gate_unextracted` kept its own C++ suffix list; `.hpp` took the `.c` path; +3 | CHECKGAP | D | yes: translate gate vs scanner suffix list | ucx01000 shipped 3 of 4 inlines; 4047->149 errors at $0 |
| 51a113d4aaa | mixed | kernel prelude imported `UNREACHABLE` from win32macros although it already defines it | MACRO | D | yes: kernel prelude vs win32macros | E0252 in every new kernel crate |
| 34ceae78c45 | mixed | 11-08 converted-cell flip guard refused a legitimate layout; +2 | BUILDGRAPH | D | yes: flip guard vs `_flip_cell_cmake` | $0.59 bought; none re-bought |
| 2a0ca0d0042 | mixed | c_oracle skipped `${VAR}/x.c` sources and reported "nothing flipped" | BUILDGRAPH | D | yes: c_oracle's CMake read vs CMake | unclear |
| ef6f5d5c945 | fix | crate-repair `cargo check` ran the debug profile; release rejects `u16<<16`; +1 | CHECKGAP | D | yes: check profile vs shipping profile | clean check, then build failed on all 3 arches |
| dfdf6e0cf38 | mixed | flip's cargo-cell refusal ran before the body-less path; +4 (incl. an LLM shift bug) | BUILDGRAPH | D | yes: 79b4694 rule vs 627312d rule; profile_derive KINDs vs targets.py | $0.06; latent: every HW ID would read vendor 0 |
| 01038223657 | fix | verify_constants false positive: module-private enum vs SDK value | CHECKGAP | D | yes: cppapp's clang enum vs substrate const | false gate fail |
| adb8daf5614 | fix | kernel cppapp port rendered CRT allocator externs | CPPMODEL | D | no | unclear |
| 6e393ce8cf4 | fix | `if(NOT CMAKE_CROSSCOMPILING)` host arm kept; include conditionality not inherited; +1 | COND | D | no | derive failed pre-payment |
| 4607b924bc2 | mixed | replay: banked `Class::m` vs skipped `Class__m`; added method appended top-level; +1 | PROVENANCE | D | yes: replay vs cppapp unit naming | replay refused |
| 20f729ae75b | mixed | `new X(*p)` implicit copy ctor fell back to the wrong ctor; +4 | CPPMODEL | D | yes (hand-bank names): port hand vs synthetic unit names | shipping-class wrong ctor; unchecked downcast |
| 3fd40728917 | fix | `CAtlStringW` aliased to the bindgen opaque type, not atl_rust's CStringW; +1 | ISLAND | D | yes: cppapp glue vs atl_rust (certmgr, mmc_new hand-patched the same) | 12 E0308/E0599 |
| 8b3daeffe79 | fix | resolve's re-island guard never fired (`allow_files` never applied); +2 | ISLAND | D | yes: resolve vs derive's recorded headers; macros liveness vs compiled-TU set | ~4 min re-derive on every resolve |
| 901575cb850 | fix | cppapp lays out TAG while the unit head gave the model the typedef, so the model wrote a second layout; +1 | CPPMODEL | LD | yes: cpp_classes.rs vs model; profile_derive dll-feature trigger vs cpp_app render trigger | E0277, E0433 |
| 1c4b2871112 | mixed | `harvest_anon_unions` skipped bitfields; stage order unenforced; +1 | REPAIR | D | no | 49 errors; ~1300 from stages skipped |
| 89a0938df49 | fix | `VENDOR_INCLUDE_ROOTS` was copied, not read; +3 | ISLAND | D | yes: profile_derive copy vs root CMakeLists | 4 pre-payment refusals; $0.09 after |
| c68995d2668 | mixed | bank without c_sha re-applied by name over re-ports | PROVENANCE | D | yes: hand bank (by name) vs current C | shipped October C semantics |
| f1bf35be5f5 | fix | msctf_c oracle linked cicero, which is now Rust | BUILDGRAPH | D | yes: c_oracle link vs flip state | oracle link fail |
| d0759b5649a | fix | c_oracle inferred flip state from history, not the working tree | BUILDGRAPH | D | yes: git history vs working tree | false bug report relayed |
| b0809088753 | fix | cpp_model saw only own-dir classes; header interfaces got no Vtbl, vptr never set | CPPMODEL | D | yes: cpp_model vs bindgen island | shipping: calls jump to 0; full regen = 225 errors (parked) |
| 13a40a91e0c | mixed | newer-purchase refusal false-rejected 25 legacy banks; +2 | PROVENANCE | D | yes: bank timestamp vs git history | would refuse 25 banks |
| e036cea1952 | mixed | `apply_hand` by NAME put old bodies over fresh purchases; +2 | PROVENANCE | D | yes: hand bank vs translate bank | $0.1446; integrate output would lose ~1540 fixes |
| 9f640d377d4 | mixed | plain-C TU hash never recorded, so changed C was skipped; +1 | PROVENANCE | D | yes: cppapp staleness vs plain-TU staleness; profile_derive vs add_cargo_module | would buy 6 of 53 changed fns |
| 978df86de0b | fix | `__vtbl` laid out ahead of the COM vptr | CPPMODEL | D | no | shipping crash (call to 0) |
| e9fbed62d60 | fix | model dropped a `#if DBG` TRACE; audit misread declarations as calls; +1 | LLMSEM | L | no | 8 false leads |
| 2a927d4d28f | mixed | c_oracle regen ignored cargo-cell interface comments and linked setuplib_c against Rust | BUILDGRAPH | D | yes: c_oracle vs cargo_cell_gen layout | invalid oracle |
| 44d6106a57e | mixed | global in `extern "C"` lost its bare symbol; oracle named a removed OBJECT lib; +1 | CPPMODEL | D | yes (oracle): c_oracle vs flip | link fail |
| 66cc66a759f | fix | islands stale after upstream merge (renumbered IDS_*) | ISLAND | D | yes: island snapshot vs current headers | wrong layout names would load |
| b5e88a57be3 | mixed | replay reverted an unbanked repair; +1 | PROVENANCE | D | yes: crate vs bank | 11 E0133 |
| 273c7f71b30 | mixed | model dropped ERRs and treated live `#if` as dead; `from_raw` vs AddRef; +3 | LLMSEM | L/LD | no | use-after-free in 5 factories; 27 hand items |
| 580a92d3c97 | fix | cpp_lower regex missed `std::size_t`, so the call seal tokenized `new(std::nothrow)` as 2 calls; +3 | PARSE | D | yes: cpp_lower vs call_seal; derive UNBLOCK vs hand arms (Vtbl) | rejected on every sample |
| daca0cb04fa | mixed | `$<TARGET_PROPERTY>` passed literally; slot pick by name; +2 | CPPMODEL | D | no | island script failed |
| d09f9fb7b3a | refac | ruff B023 | - | - | - | - |
| 3721c55ee32 | fix | format-only DPRINT1 mapping misplaced a shared format | REWRITE | LD | no | every putFeature traced |
| 21ce85497ab | fix | same-named static variadics collapsed into one shim; +2 | REWRITE | D | yes (grammar fns): resolve's "own fn" vs flex/bison output | link: symbol defined twice |
| 84bdd778968 | fix | prelude copies of the i386 island carried `extern "stdcall"`; +1 (classpnp asm, origin unclear) | ABI | D | yes: i386 island vs all-arch prelude | 20 crates; classpnp 8-byte cmpxchg on a LONG |
| 383f81ec78b | fix | `refresh_c_transcript` kept trailing blanks | REWRITE | D | yes: refresh_c_transcript vs assemble_file | diff --check fail |
| baa154eb3ba | feat | (re-port) model dropped both FIXMEs | LLMSEM | L | no | $0.22 |
| d3df2505ec3 | fix | GUID-drop lazy regex deleted 30 bought fns; `_PARAM` regex promoted cdecl slots; +4 | PARSE | D | yes (consensus "ambiguous"): resolve | 30 bought fns deleted on every integrate |
| 17b94b3edf1 | dup | identical patch to d3df2505ec3 (same patch-id) | - | - | - | - |
| 11374ae095b | fix | 47 cargo modules flipped before the generator wrote kept-on-disk; no owner found; +1 | BUILDGRAPH | D | yes: cargo_cell_gen vs profile_derive; macro_authority | 2 pre-payment refusals |
| 67c19a95404 | fix | vtbl_gen counted `#ifdef` ERROR nodes as slots (also found a real C vtable bug) | PARSE | D | no | refused table |
| b7a8b528f16 | refac | ruff E501 | - | - | - | - |
| c9d955c4b81 | fix | postprocess dropped `__EXCEPT_PAGE_FAULT`, so the handler always ran; +5 LLM bugs | REWRITE | D | no | 7/15 Wine suites crashed; heap overrun |
| f7bd8ba9f5e | fix | transmute source typed `extern "C"` for WINAPI fns | ABI | L | no | 47 hand fixes |
| d223f038cba | mixed | `merge_prologue` matched includes by spelling; consensus vote typed HKEY as usize; +2 LLM | ISLAND | D | yes: consensus across modules vs island | 205->0 at $0; 69 hand items |
| caa76825284 | refac | ruff UP031 | - | - | - | - |
| 0ed406a400d | fix | Wine SEH statement macros sealed as facts; same-stem TUs overwrote; +1 | MACRO | D | yes (stems): two TUs to one output module | 1-fn file replaced 54 bodies |
| cfa75707f60 | mixed | `module_is_unicode` read the `set_module_type` the cell conversion removed | BUILDGRAPH | D | yes: rustconv vs cell build.rs | unclear |
| 79b4694d2e2 | mixed | port flip re-flipped a converted cell | BUILDGRAPH | D | no | every arch failed configure |
| f6dd33269c4 | fix | INITGUID storage only for GUIDs the translation names | ISLAND | D | no | link fail on all arches |
| 8603ac50d4b | fix | header `static const` (bindgen extern) exported per unit | ISLAND | D | yes: bindgen extern vs C internal linkage | multiple-definition link fail |
| 586aeb4ea49 | fix | `[T;0]` island extern shadowed the crate's definition | ISLAND | D | yes: island vs crate definition | first build failed on all 3 arches |
| d8e68e16386 | fix | model moved the channel inside `WARN!(ch,..)` | MACRO | LD | no | 4 sites |
| c7829b088a9 | feat | repair rules for switch-break and `is_null` on u64 | REPAIR | LD | no | 22 + 15 sites |
| df8146b842f | mixed | nested-struct names; C `case (A\|B)` became Rust alternation; +2 | ISLAND | D | no | 69 E0412 per arch |
| fa6cc866965 | mixed | 7 LLM logic bugs; consensus did not yield to the island enum; +2 det | LLMSEM | L | yes (consensus): resolve vs island | $0.92 + $0.06 |
| 92a67e96e05 | feat | caller-locals for macros; bitfield accessors | - | - | - | 370 sites |
| 3748c48b615 | fix | VK_CALL member macro ported as `$f:ident`; debug fold produced unparseable else | MACRO | D | no | 247 errors |
| b28fc4ad629 | feat | member-paste macro expansion | - | - | - | 590 sites |
| 4d58390ea1f | fix | unseal left reserved keyword `priv`; preamble prompt carried c2rust tables; +1 | PARSE | D | yes (preamble): c2rust tables vs prompt | $5.25 pass; 9 false rejects recovered $0; truncated at 32K |
| b5f758942f4 | fix | `PRINTF_ATTR` lost scan of 52/318 fns; +1 | PARSE | D | no | 26/29 TUs refused pre-payment |
| 49999049b41 | fix | oracle twin `d3dwine_c` made the island owner ambiguous | BUILDGRAPH | D | yes: c_oracle vs profile_derive | pre-payment refusal |
| d30557f116f | mixed | C front ends ran over the Rust wined3d (would grade Rust against itself) | CHECKGAP | D | no | none (caught pre-flip) |
| 680b8c05a67 | fix | pointer_depth "restored" the model's correct sizeof; dsound alias ABI (LLM); +1 | REWRITE | D | yes: model's sizeof vs pointer_depth | 2 shipping crashes + latent heap overflow |
| 5cb14d9188a | fix | module-own cast macro owned by neither the macros stage nor facts; consensus never GC'd; +1 | MACRO | D | yes: sdk_macros vs clang facts | dropped unreported every round |
| 1076c3ae0c2 | mixed | model re-declared an island enum from memory (=18 vs ~0U); +4 det | LLMSEM | L | yes: model vs island | $0.83; 4783 errors hidden; 33 banks nearly re-keyed |
| 2404adb4158 | mixed | 4 LLM bugs (cdecl as stdcall, shift, TRACEs, min); integrate rewrote `max(`; +3 det | LLMSEM | L | yes (det part): profile_derive vs body-less shims | $1.14; 2580 errors hidden |
| 070cb9046b5 | mixed | derive refused on a DEAD_TU; existing rewriter never run; +1 LLM | CHECKGAP | D | yes: two offsetof rewriters | $0.43 |
| 627312da249 | mixed | flip refused a body-less module | BUILDGRAPH | D | yes: flip vs cargo-cell layout | refused |
| a5e8a66669d | mixed | truthiness repair non-idempotent; GUID TU led the island; +2 | REPAIR | D | yes (winternl BOOL vs BOOLEAN, C headers) | 115 nested wrappers; 2364->0 |
| fd8ac91ad91 | mixed | stock c2rust ICE; version string cannot prove patched | CHECKGAP | D | no | unclear |
| 425e3d99290 | mixed | C extern became a second static; `sizeof(*p)` as pointer size; +3 | LLMSEM | L | yes (in output): two statics | $0.75; every i386 guest died after loader; heap overrun |
| 4deb895455c | fix | generated debug macros swallowed their arguments | CHECKGAP | D | no | 413 errors hidden in 38 crates |
| 3fb70ec62d2 | fix | two audits computed dead lines separately; macro redefinition ignored; +1 | COND | D | yes: dead-body audit vs switch-const audit | 99 false blocking errors |
| c5fb14a2e57 | mixed | bitwise NOT of BOOL (LLM); cohab_stub double decoration | LLMSEM | L | no | $0.13 |
| d5270e03cb7 | fix | scanner appended `;` to a condition line, making `if(...);` | PARSE | D | no | a re-purchase would have bought a wrong body |
| e381c6a1a3f | fix | call seal decided `#if` arms from the body only | COND | D | yes: call_seal vs live_arm_audit (whole file) | unclear |
| 1174c5d6410 | fix | resolve re-derived the consensus block and undid hand edits | PROVENANCE | D | yes: generator vs hand edit | silent revert |
| 5a4d13aee5f | fix | port data edited CMake under a running build; failure unexplained | BUILDGRAPH | D | no | LINK_FAIL misclassified |
| 4711352575c | feat | difftest-contract env probes (2 Wine C bugs fixed in Rust) | - | - | - | - |
| 77b58e59c6a | fix | whole-module hand bank re-added a dropped rendered table | PROVENANCE | D | yes: integrate drop vs apply_hand order | 10-body drift |

Commit types (tallied from the table, 88 rows): 44 fix, 33 mixed, 5 feat, 5 refac, 1 dup. These are my labels; the boundary between fix and mixed is a judgment call.

## Summary

### Defects by root-cause category (176 defect rows, tallied)

| category (mine) | what it is | count | origin split | representative |
|---|---|---|---|---|
| **LLMSEM** | model's translation is semantically wrong: constants, argument order, sizeof, int promotion, dropped prints, recall | 29 | L 25, LD 1, U 3 | c9d955c4b81, 425e3d99290, fa6cc866965 |
| **BUILDGRAPH** | the tool's view of which sources and targets a module has, and its flip state, disagrees with the real CMake/cargo state, mostly after a flip or cargo conversion | 22 | D 22 | 11374ae095b, dfdf6e0cf38, 2a927d4d28f |
| **ISLAND** | the island/prelude substrate is wrong, incomplete, stale, or misordered (header closure, define order, features, bindgen-vs-C linkage) | 19 | D 17, LD 1, C 1 | d223f038cba, 89a0938df49, 586aeb4ea49 |
| **PROVENANCE** | which copy of a body or item is authoritative: banks keyed by name not content, unbanked repairs, generators overwriting hand edits, unit-name collisions | 17 | D 17 | e036cea1952, c68995d2668, 1174c5d6410 |
| **PARSE** | hand-rolled regex / tree-sitter / line heuristics misread C, C++, CMake or Rust syntax | 15 | D 15 | d3df2505ec3, d5270e03cb7, b5f758942f4 |
| **CHECKGAP** | a gate or audit measures something other than what ships: wrong profile, silent pass, false refusal, args swallowed, self-comparison | 15 | D 15 | ef6f5d5c945, 3d9f0db80b2, 4deb895455c |
| **CPPMODEL** | C++ semantics mis-modelled by cppapp/cpp_lower (vtable layout, ctors, casts, linkage) | 13 | D 9, LD 4 | b0809088753, 978df86de0b, 20f729ae75b |
| **REWRITE** | a deterministic post-pass corrupts correct code, or two passes conflict | 11 | D 10, LD 1 | 680b8c05a67, c9d955c4b81, 2404adb4158 |
| **MACRO** | which stage owns a C macro and how it lowers (seal vs statement macro, hygiene, paste) | 10 | D 7, LD 3 | 0ed406a400d, 5cb14d9188a, 3748c48b615 |
| **COND** | preprocessor or CMake conditional liveness decided wrongly | 10 | D 6, L 4 | e381c6a1a3f, 3fb70ec62d2, 6e393ce8cf4 |
| **ABI** | calling convention chosen wrong | 9 | D 4, L 4, LD 1 | 680b8c05a67, 84bdd778968, d3df2505ec3 |
| **REPAIR** | crate-repair rule missing, too broad, or non-idempotent | 6 | D 3, LD 2, U 1 | a5e8a66669d, 4607b924bc2, 1c4b2871112 |

### LLM output vs deterministic state

- **Deterministic code was wrong: 125 of 176 (71%)**, in 71 distinct commits.
- **LLM output was wrong: 33 (19%)**.
- **LLM output was wrong because deterministic code fed it a bad or missing input: 13 (7%)**. Typical case: a construct left unlowered, so the model invented a call (f58a6fbd9f4, 901575cb850).
- **Origin not stated in the body: 4**. **C headers themselves: 1**.
- All model-originated defects (L + LD) come to 46, in 25 commits. So deterministic-state defects outnumber model-originated ones about **2.7 : 1**.
- **What fails differs by origin.**
  - LLM defects mostly show up as **runtime logic bugs** found by grading against the C: Wine suites, modrun, ladder. Examples: c9d955c4b81, 425e3d99290, fa6cc866965.
  - Deterministic defects mostly show up as **refusals, link or configure failures, error floods, or silent reverts**.
  - The worst deterministic ones still shipped runtime crashes:
    - pointer_depth's bad "repair" (680b8c05a67)
    - the dropped SEH marker (c9d955c4b81)
    - vptr layout (978df86de0b, b0809088753)
    - stale hand banks putting old C semantics back (c68995d2668)
  - These also have a larger reach per bug: one rule touched many modules at once, for example 30 bought functions deleted on every integrate (d3df2505ec3).
- **Sealing/recall:** only one defect in the corpus is explicitly a permuted *sealed* constant (c9d955c4b81, CertAddStoreToCollection).
- **Effect of the seal on false rejects:** 2 commits show the seal or unseal machinery wrongly *rejecting* correct model output, 580a92d3c97 and 4d58390ea1f (9 bodies). One more shows a repair overriding correct output: 680b8c05a67, where the model was right and pointer_depth was wrong.

### Multi-place re-derivation

**66 of 176 defects (38%)** are a fact that one module re-derived when another already had it, and the two disagreed. By category: BUILDGRAPH 17, PROVENANCE 15, ISLAND 14, CHECKGAP 4, then 3 or fewer in each of the others. The pieces of state that 3+ commits show being re-derived inconsistently:

1. **A module's source list, target identity and flip/cargo-cell state.** 14 commits: 9f640d377d4, 11374ae095b, 2404adb4158, 627312da249, dfdf6e0cf38, 34ceae78c45, 2a0ca0d0042, 2a927d4d28f, 44d6106a57e, f1bf35be5f5, d0759b5649a, 49999049b41, cfa75707f60, 07fa684bd5f.
   - Re-derived independently by `profile_derive`, `c_oracle`, `port` (flip, data), `__main__.resolve_target`, `macro_authority`/`c2rust_anchor`, and rustconv's `module_is_unicode`.
   - The real source of truth is CMakeLists plus vibeos-codegen's `cargo_cell_gen`, which the flip keeps rewriting.
   - Each flip or cell conversion invalidated another reader's parse.
2. **Which copy of a function body is authoritative: banks, hand banks, replay, generated blocks.** 10 commits: e036cea1952, 13a40a91e0c, c68995d2668, 9f640d377d4, 4607b924bc2, 20f729ae75b, b5e88a57be3, 77b58e59c6a, 1174c5d6410, 0ed406a400d.
   - Modules: `port.apply_hand` (by name), the translate bank (by text), `port replay` (`Class__m` vs `Class::m`), plain-TU vs cppapp staleness, `prelude_resolve`'s consensus block vs hand edits, and `profile_derive.unique_unit_stems` vs `port._unit_mod`.
3. **Preprocessor/CMake liveness: which `#if` arm or `#define` is live.** 10 commits: e381c6a1a3f, 3fb70ec62d2, 8b3daeffe79, 6e393ce8cf4, fa6cc866965, 67c19a95404, plus the LLM guessing it in 273c7f71b30, 070cb9046b5, 425e3d99290 and fa6cc866965.
   - Deterministic modules that each decide it: `dead_regions`, `call_seal`, `live_arm_audit`, `profile_derive`'s dead-body and switch-const audits, `port macros`, `verify_c_signatures`, `vtbl_gen`.
   - cppapp leaves `#if` for the model to guess (b5e88a57be3 lists this as owed).
4. **Type/constant definitions held in several copies:** the bindgen island, c2rust output, the model's own re-declarations, cppapp's `cpp_classes.rs`, `prelude_resolve` tree-consensus copies, and atl_rust. 12 commits: 34ceae78c45, 901575cb850, 3fd40728917, 1076c3ae0c2, fa6cc866965, d223f038cba, d3df2505ec3, 5cb14d9188a, 586aeb4ea49, 8603ac50d4b, b0809088753, 425e3d99290.
5. **Calling convention of a function or function-pointer type.** 8 commits: 680b8c05a67, 2404adb4158, f7bd8ba9f5e, d223f038cba, 84bdd778968, d3df2505ec3, 3d9f0db80b2, fa6cc866965.
   - Decided separately by the model, the i386 island copied into all-arch preludes (`prelude_resolve`), `normalize_island_abi`'s regex, several crate-repair ABI rules, and `port integrate`'s alias-from-C-typedef rule.
   - The C typedef is the one source that already knows the answer.
6. **The island header/define set.** 6 commits: 3ad7869b299, 89a0938df49, 8b3daeffe79, 580a92d3c97, d223f038cba, a5e8a66669d.
   - Modules: `profile_derive` vs `gen_driver_types.sh`'s hand-written per-module arms, the copied `VENDOR_INCLUDE_ROOTS`, the prelude's island aliases, and resolve's re-island guard.
7. **Which stage owns a given C macro.** 5 commits: 5cb14d9188a, 51a113d4aaa, 3d9f0db80b2, 0ed406a400d, d3df2505ec3.
   - Candidates: `sdk_macros`, `fact_seal`/clang facts, the `prelude_resolve` shared macros, win32macros-rust, and the kernel prelude.
8. **The sizeof target, pointer vs pointee.** 3 commits: 680b8c05a67 (`pointer_depth` overrode the model), 425e3d99290 and c9d955c4b81 (the model got it wrong). Sizeof is decided both by the model and by `pointer_depth`/`sizeof_restore`.

### Caveats

- The categories are mine, and a few rows could reasonably go in another one. Examples: 3fd40728917's stale-sibling-import row is under PROVENANCE, and 13a40a91e0c's storport sizing is LLMSEM with origin "U".
- The "multi-place" call is "yes" only where the body names both sides or says "as X does" or "its own list". Where it doesn't, I marked "no", so 66 is a floor.
- 17b94b3edf1 is excluded from every count as a duplicate of d3df2505ec3.

## Per-defect rows (the source of every count)

Columns: sha, category, origin, multi-place (Y/N), defect. Re-tally with
`awk -F"\t" '{print $3}' | sort | uniq -c` on the block below.

```tsv
37cf8023b13	PARSE	D	N	cpp_lower placement-new pattern missed PVOID typedef spelling; 7 placements unlowered
f58a6fbd9f4	CPPMODEL	LD	N	placement new / &C::m unlowered; model invented new(ptr) and fn names
3ad7869b299	ISLAND	D	Y	prototype-only header not promoted (WdfRegisterClassLibrary)
3ad7869b299	ISLAND	D	Y	island-alias in prelude counted as provided; header dropped/re-added each derive
07fa684bd5f	BUILDGRAPH	D	Y	bare --target winspool resolved to nonexistent dir; export-loss gate silently empty
3d9f0db80b2	CHECKGAP	D	Y	_gate_unextracted own C++ suffix list vs scanner's; ucx01000 shipped 3 of 4 inlines
3d9f0db80b2	PARSE	D	N	scanner dropped FORCEINLINE T* NTAPI f( with unknown T
3d9f0db80b2	MACRO	D	Y	resolve: sibling module fn evicted shared macro of same name
3d9f0db80b2	ABI	LD	N	callbacks defined with wrong ABI (repair rule fn_definition_abi)
51a113d4aaa	MACRO	D	Y	kernel prelude imported UNREACHABLE from win32macros that kernel prelude defines (E0252 every new kernel crate)
34ceae78c45	BUILDGRAPH	D	Y	11-08 converted-cell flip guard refused the shims-compile layout _flip_cell_cmake exists for
34ceae78c45	ISLAND	LD	Y	model struct under typedef name vs c2rust tag struct; every shape.c table E0308
34ceae78c45	LLMSEM	L	N	load_OT_feature do/while exit test outside loop
2a0ca0d0042	BUILDGRAPH	D	Y	c_oracle --pre-flip skipped ${VAR}/x.c sources, reported nothing flipped
ef6f5d5c945	CHECKGAP	D	Y	crate-repair cargo check ran debug profile; release rejects u16<<16; checked clean then failed build x3
ef6f5d5c945	ISLAND	D	Y	FORCEINLINE wdm.h fns declared as imports by bindgen; 3 drivers carried private copies; unresolved link
dfdf6e0cf38	BUILDGRAPH	D	Y	flip's cargo-cell refusal (79b4694) ran before body-less path (627312d); every cargo-linked driver refused
dfdf6e0cf38	BUILDGRAPH	D	N	body-less flip never wrote body into link order; hdaudbus linked only the stub
dfdf6e0cf38	REWRITE	D	N	postprocess.fix_enum_variants rewrote a parameter binding into enum const pattern
dfdf6e0cf38	BUILDGRAPH	D	Y	profile_derive did not know cargo KIND kmdfdriver/wdmdriver/kerneldll (targets.py knew)
dfdf6e0cf38	LLMSEM	L	N	HDA_PDOQueryId shifted u16/u8 in own width (C promotes); every HW ID vendor 0
01038223657	CHECKGAP	D	Y	verify_constants_enums false positive: module-private enum vs SDK constant
6e393ce8cf4	COND	D	N	if(NOT CMAKE_CROSSCOMPILING) host arm kept; host defines in DLL island
6e393ce8cf4	COND	D	N	include conditionality judged per-file, not inherited down the walk
4607b924bc2	PROVENANCE	D	Y	replay: skipped Class__m not counted for banked Class::m; added method appended top-level; replay refused
4607b924bc2	REPAIR	D	N	E0530 rename collision checked file-wide; one hand bank blocked 3 fns
20f729ae75b	CPPMODEL	D	N	new X(*p) implicit copy ctor fell back to __new_0 (wrong ctor, ImageListData)
20f729ae75b	CPPMODEL	LD	N	dynamic_cast lowered unchecked; selected CLASS row treated as device
20f729ae75b	REPAIR	U	N	[0;N] baked one arch's N
20f729ae75b	PROVENANCE	D	Y	port hand: Class::m vs synthetic Class__m names; replay rc=2 when C changed under purchase
20f729ae75b	CHECKGAP	D	N	resolve silently dropped names no prototype declares
3fd40728917	ISLAND	D	Y	cppapp glue aliased CAtlStringW to bindgen opaque type vs atl_rust CStringW (2 modules hand-patched same)
3fd40728917	PROVENANCE	D	Y	resolve stale-sibling check ignored cppapp's named re-exports (E0252)
8b3daeffe79	CPPMODEL	D	N	clang's 'union (unnamed at ..)' spelling written verbatim as a type
8b3daeffe79	COND	D	Y	port macros judged live #defines from .c TUs only (C++ TUs ignored)
8b3daeffe79	ISLAND	D	Y	resolve re-island guard checked dp.allow_files which derive never applies; ~4 min re-derive every resolve
901575cb850	CPPMODEL	LD	Y	cppapp lays out TAG but unit head gave model the typedef; model wrote a 2nd layout (E0277)
901575cb850	ISLAND	D	Y	profile_derive dll feature keyed on BEGIN_OBJECT_MAP, cpp_app renders on CComModule (E0433)
1c4b2871112	REPAIR	D	N	harvest_anon_unions skipped bitfields in anonymous member (49 errors)
1c4b2871112	CHECKGAP	D	N	stage order unenforced: resolve run without integrate/macros (~1300 errors)
89a0938df49	ISLAND	D	Y	VENDOR_INCLUDE_ROOTS copied not read from root CMakeLists; all win32k TUs refused
89a0938df49	CHECKGAP	D	N	unresolved include in sibling TU blocked whole module
89a0938df49	BUILDGRAPH	D	N	shared TU path joined to module dir; report died on nonexistent file
89a0938df49	CHECKGAP	D	N	ALREADY TRANSLATED gate counted all fns under --fn
c68995d2668	PROVENANCE	D	Y	bank without c_sha re-applied by name over re-ports; SelectVolume/format_main shipped October C
f1bf35be5f5	BUILDGRAPH	D	Y	msctf_c oracle linked cicero which is now Rust; oracle link fail
d0759b5649a	BUILDGRAPH	D	Y	c_oracle read flip state from history vs working tree; misleading guess relayed as bug
b0809088753	CPPMODEL	D	Y	cpp_model recorded only own-dir classes; header interfaces laid out by bindgen w/o Vtbl; vptr never set, calls jump to 0
13a40a91e0c	PROVENANCE	D	Y	newer-purchase refusal false-rejected 25 legacy banks (cppapp re-render re-buys)
13a40a91e0c	PROVENANCE	D	N	path-limited git --before returned upstream commit's copy
13a40a91e0c	LLMSEM	U	N	storport relations buffer sized by size_of DEVICE_OBJECT per slot
e036cea1952	PROVENANCE	D	Y	apply_hand by NAME put old PortSendReportLuns etc. over bodies just bought for new C
e036cea1952	PROVENANCE	D	Y	port integrate rewrites whole files, loses post-port fixes (~1540 errors)
e036cea1952	LLMSEM	U	N	ANYSIZE_ARRAY indexed with bounds check (panic for id>0)
9f640d377d4	BUILDGRAPH	D	Y	profile_derive refused add_cargo_module kernelmodedriver re-derive
9f640d377d4	PROVENANCE	D	Y	plain C TU C-hash never recorded; changed upstream C skipped as done (6 vs 53 fns)
978df86de0b	CPPMODEL	D	N	__vtbl laid out before COM vptr; SHCreatePropertyBagOnMemory crash (call to 0)
e9fbed62d60	LLMSEM	L	N	softkbd #if DBG TRACE dropped
e9fbed62d60	CHECKGAP	D	N	live_arm_audit read declarations/inline-expanded macros as dropped calls (8 false leads)
2a927d4d28f	BUILDGRAPH	D	Y	c_oracle regen ignored cargo-cell --interface comments; dropped _c libs, linked setuplib_c against Rust
44d6106a57e	CPPMODEL	D	N	global inside extern "C" lost bare symbol; flipped DLL link fail
44d6106a57e	BUILDGRAPH	D	Y	c_oracle named OBJECT lib the flip removed
66cc66a759f	ISLAND	D	Y	islands stale after upstream merge (input.cpl IDS_* renumbered, CW_USEDEFAULT16); ddk enum consts stale
b5e88a57be3	PROVENANCE	D	Y	replay reverted an unbanked repair (g_PolicyItems &raw const, 11 E0133)
b5e88a57be3	CHECKGAP	D	N	cppapp ATLTRACE swallowed its arguments
273c7f71b30	LLMSEM	L	N	model dropped ERRs (22 propbag, 9/12 autocomp)
273c7f71b30	COND	L	N	model treated live #if (_WIN32_WINNT < VISTA) as dead
273c7f71b30	CPPMODEL	LD	N	CComPtr::from_raw(new) instead of AddRef; factories returned freed objects
273c7f71b30	LLMSEM	L	N	g_pCachedBag raw pointer instead of owning CComPtr
580a92d3c97	PARSE	D	Y	cpp_lower tag regex missed std::size_t; call seal tokenized new(std::nothrow) as 2 calls, rejected every sample
580a92d3c97	PARSE	D	N	gen_driver_types re-bind missed DECLARE_INTERFACE_IID_ headers
580a92d3c97	ISLAND	D	Y	UNBLOCKed interface did not bring its Vtbl (hand arms did)
580a92d3c97	CPPMODEL	D	Y	REFIID reborrow done in general thunk path but not re-installed-table path
daca0cb04fa	BUILDGRAPH	D	N	$<TARGET_PROPERTY:..> passed literally to island script
daca0cb04fa	CPPMODEL	D	N	slot pick by name put overload in wrong interface slot
daca0cb04fa	CPPMODEL	D	N	derived override did not re-install base's interface table (pure thunk stayed)
3721c55ee32	REWRITE	LD	N	format-only DPRINT1 mapping misplaced a format shared across TRACE/FIXME
21ce85497ab	REWRITE	D	N	two TUs' same-named static variadics collapsed into one shim; duplicate symbol
21ce85497ab	ISLAND	D	N	INITGUID storage ignored module's generated widl headers
21ce85497ab	BUILDGRAPH	D	Y	resolve dropped flex/bison grammar fns as header inlines
84bdd778968	ABI	D	Y	prelude copies of i386 island carried extern "stdcall" to all arches
84bdd778968	LLMSEM	U	N	classpnp inline asm i32 in reg operand: 8-byte cmpxchg across two LONGs
383f81ec78b	REWRITE	D	Y	refresh_c_transcript kept trailing blanks assemble_file strips
baa154eb3ba	LLMSEM	L	N	model dropped both FIXMEs in ITcpipProperties_fnUnknown2
d3df2505ec3	PARSE	D	N	integrate GUID-copy-drop lazy regex deleted 30 bought fns on every integrate
d3df2505ec3	ABI	D	N	normalize_island_abi _PARAM no word boundary; cdecl slots promoted to system on 64-bit
d3df2505ec3	MACRO	D	N	fact_seal sealed cast macros (BAD_CAST) as values
d3df2505ec3	PROVENANCE	D	Y	resolve: const re-declared by several modules classed ambiguous
d3df2505ec3	PARSE	D	N	island_enum_aliases regex missed __WIDL_ double underscore
d3df2505ec3	REPAIR	LD	N	lpVtbl = addr_of_mut!(StaticVtbl) E0596
11374ae095b	BUILDGRAPH	D	Y	~47 cargo modules flipped before generator wrote kept-on-disk block; profile_derive found no owner
11374ae095b	BUILDGRAPH	D	Y	macro_authority/c2rust_anchor found no compile command for no-C module
67c19a95404	PARSE	D	N	vtbl_gen counted #ifdef/#endif ERROR nodes as slots
c9d955c4b81	REWRITE	D	N	postprocess dropped __EXCEPT_PAGE_FAULT marker; handler always ran; 11 encoders always failed
c9d955c4b81	LLMSEM	L	N	permuted sealed constant E_INVALIDARG for StoreTypeCollection
c9d955c4b81	LLMSEM	L	N	sizeof(*info) of LPSTR as size_of CHAR; OID overwrote its pointer
c9d955c4b81	LLMSEM	L	N	context_from_ptr applied twice
c9d955c4b81	LLMSEM	L	N	CRYPT_CopyChainToElement under-allocated (heap overrun)
c9d955c4b81	LLMSEM	L	N	Wine TRACE/FIXME translated as always-on DPRINT1 (17 sites)
f7bd8ba9f5e	ABI	L	N	transmute source fn type extern "C" for WINAPI fns (47)
d223f038cba	ISLAND	D	Y	merge_prologue matched includes by spelling; define landed after header; no CNG fields
d223f038cba	PROVENANCE	D	Y	consensus vote: one usize literal outvoted HKEY casts; wrong value on 64-bit
d223f038cba	LLMSEM	L	N	CryptRetrieveObjectByUrlW OID/timeout args swapped
d223f038cba	LLMSEM	L	N	!warned bitwise NOT on BOOL
0ed406a400d	MACRO	D	N	fact_seal sealed Wine __TRY/__EXCEPT statement macros; bodies came back as fact tokens
0ed406a400d	PROVENANCE	D	Y	same-stem TUs (store.c, reactos/store.c) both became store.rs; 1-fn file replaced 54 bodies
0ed406a400d	MACRO	LD	N	curried TRACE_(ch)(..) / offsetof(T,a.b) not handled by integrate
cfa75707f60	BUILDGRAPH	D	Y	module_is_unicode read set_module_type which cell conversion removed (shell32)
79b4694d2e2	BUILDGRAPH	D	N	port flip re-flipped a converted cell; every arch failed configure
f6dd33269c4	ISLAND	D	N	INITGUID storage only for GUIDs translation names; linked vkd3d needed 38 more; link fail all arches
8603ac50d4b	ISLAND	D	Y	bindgen extern for header static const; #[no_mangle] on each copy; multiple definition
586aeb4ea49	ISLAND	D	Y	[T;0] island extern shadowed crate's definition; panics at build only (cargo check lint gap)
d8e68e16386	MACRO	LD	N	model moved channel inside WARN!(ch,..)
c7829b088a9	REPAIR	LD	N	switch-closing break in match arm (E0268); is_null on u64 handle
df8146b842f	ISLAND	D	N	nested struct bindgen-prefixed name (69 E0412/arch)
df8146b842f	LLMSEM	LD	N	C case (A|B) became Rust alternation pattern
df8146b842f	MACRO	LD	N	curried WARN_(ch)(..)
df8146b842f	PARSE	D	N	local_macros: same-named struct shadowed header fn regardless of span
fa6cc866965	COND	L	N	StrFormatByteSizeW shipped dead arm under invented cfg; IsQSForward/ReadGUID took dead VISTA arm
fa6cc866965	LLMSEM	L	N	PathMatchSpecW !lstrcmpW(..)==0
fa6cc866965	LLMSEM	L	N	PATH_CHAR_CLASS_ANY inferred as 0x3ff
fa6cc866965	LLMSEM	L	N	wvnsprintfA stepped va_args by pointer width
fa6cc866965	ABI	L	N	StrRChr comparator typed cdecl for WINAPI
fa6cc866965	LLMSEM	L	N	two unaligned registry DWORD reads
fa6cc866965	PROVENANCE	D	Y	stale consensus copy did not yield to island enum; static copied for aliased CLSID_NULL
fa6cc866965	ABI	D	N	cohab_stub sized int128 wrong on i386
fa6cc866965	COND	D	N	verify_c_signatures compared non-live preprocessor arms
3748c48b615	MACRO	D	N	VK_CALL member-param macro ported as $f:ident (247 errors)
3748c48b615	REWRITE	D	N	debug fold left `} else WINE_TRACE!(..);` unparseable
4d58390ea1f	PARSE	D	N	unseal left reserved keyword priv; 9 bodies rejected unparseable
4d58390ea1f	CHECKGAP	D	Y	preamble prompt carried c2rust-supplied tables; 52K chars truncated at 32K output tokens
b5f758942f4	PARSE	D	N	PRINTF_ATTR(4,5) lost scan of 52/318 fns
b5f758942f4	CHECKGAP	D	N	c2rust bitfield static initializer and _mm_pause made TUs unanchorable (pre-payment refusals)
49999049b41	BUILDGRAPH	D	Y	c_oracle twin d3dwine_c made profile_derive ambiguous
d30557f116f	CHECKGAP	D	N	DirectX C front ends ran over Rust wined3d; would grade Rust vs itself
680b8c05a67	ABI	L	N	FnCreateInstance cdecl alias written extern "system"; i386 stack 8 bytes off in every CreateInstance
680b8c05a67	REWRITE	D	Y	pointer_depth 'restored' correct model sizeof(ptr) to struct; ddraw heap overrun, d3d8/9 zero-byte alloc
5cb14d9188a	PROVENANCE	D	N	resolve consensus copies never GC'd; outlived users
5cb14d9188a	MACRO	D	Y	module-own cast-topped #define owned by neither macros stage nor facts; dropped unreported
1076c3ae0c2	LLMSEM	L	Y	model re-declared island enum from memory, WINED3D_TSS_INVALID=18 vs ~0U
1076c3ae0c2	REWRITE	D	N	macros stage rendered C tag keyword in type position; 4783 errors
1076c3ae0c2	ISLAND	D	N	resolve treated a called name as missing type; islanded wspiapi.h
1076c3ae0c2	PARSE	D	N	DECLSPEC_HOTPATCH hid Direct3DCreate8/9; global blanking would re-key 33 banked bodies
1076c3ae0c2	PARSE	D	N	vtbl_gen read fn-pointer parameter names as slots
2404adb4158	ABI	L	N	pfnCreateInstance cdecl typed stdcall
2404adb4158	LLMSEM	L	N	get_flexible_vertex_size shift by up to 44
2404adb4158	LLMSEM	L	N	three TRACEs dropped or invented placeholder
2404adb4158	LLMSEM	L	N	min() narrowed UINT64
2404adb4158	REWRITE	D	N	integrate turned core::cmp::max( / x.max( into macro call
2404adb4158	REWRITE	D	N	sizeof_restore rewrote a type alias
2404adb4158	BUILDGRAPH	D	Y	body-less cell's shims sources not owned in profile_derive
070cb9046b5	CHECKGAP	D	N	derive refused module for a DEAD_TU
070cb9046b5	REWRITE	D	Y	null_offset_to_offset_of rewriter existed but rustconv never ran it (8 deref_nullptr)
070cb9046b5	COND	L	N	kept MsgWaitForMultipleObjectsEx compiled only #ifndef __REACTOS__
627312da249	BUILDGRAPH	D	Y	port flip refused body-less module (no add_library list)
a5e8a66669d	REPAIR	D	N	crate-repair truthiness wrapped assert! each pass; 115 nested layers
a5e8a66669d	ISLAND	D	N	GUID-only TU led island wrapper; NONAMELESSSTRUCT order wrong
a5e8a66669d	ISLAND	C	Y	wine/winternl.h BOOL prototypes vs ReactOS BOOLEAN
a5e8a66669d	MACRO	D	N	__FILE__ inside concat! expected literal
fd8ac91ad91	CHECKGAP	D	N	stock c2rust ICE on __stdcall; version string cannot tell patched from stock
425e3d99290	LLMSEM	L	Y	C extern variable became second never-assigned static; every i386 guest died after loader
425e3d99290	LLMSEM	L	N	sizeof(*p) as size_of_val(&p); AFD heap overrun
425e3d99290	LLMSEM	L	N	32-bit AFD structs not packed(4)
425e3d99290	COND	L	N	#ifdef arch arms flattened
425e3d99290	PARSE	D	N	profile_derive could not read OR-chained if(ARCH STREQUAL)
4deb895455c	CHECKGAP	D	N	generated debug macros swallowed arguments; 413 errors hidden in 38 crates
3fb70ec62d2	COND	D	Y	dead-body audit and switch-const audit computed dead lines separately; 99 false blocking errors
3fb70ec62d2	PARSE	D	N	macro scanner keyed on name ignoring redefinition (FE x5)
c5fb14a2e57	LLMSEM	L	N	devcpux !*bFirst != 0 bitwise NOT
c5fb14a2e57	ABI	D	N	cohab_stub double decoration __DxApi@20@20 on i386
d5270e03cb7	PARSE	D	N	scanner appended ; to last line of multi-line if; would buy if(...); body
e381c6a1a3f	COND	D	Y	call seal decided #if arms from body only; live_arm_audit used whole file
1174c5d6410	PROVENANCE	D	Y	resolve re-derived consensus block, silently undid hand edits
5a4d13aee5f	BUILDGRAPH	D	N	port data edited CMake under running build; LINK_FAIL unexplained
77b58e59c6a	PROVENANCE	D	Y	whole-module hand bank applied after integrate restored the dropped rendered table
adb8daf5614	CPPMODEL	D	N	kernel cppapp port rendered CRT allocator externs a kernel module cannot have
```
