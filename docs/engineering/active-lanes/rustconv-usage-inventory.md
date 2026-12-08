# rustconv usage inventory (2026-12-05)

The first step of tooling-rust-plan.md item 5: which entry points are actually being run.
This is a measurement of who called each entry point, not of which code those entry points
reach.

**Method.** Every Bash `tool_use` command in `~/.claude/projects/*/*.jsonl` (17 projects),
plus every shell call in `~/.codex/sessions` (68 files). Each command line is matched
against:
- `rustconv <sub>` / `-m rustconv <sub>`, where `<sub>` is any key in `__main__`'s
  `add_parser` calls or its `commands` dispatch table. `port` is only in the table.
- `rustconv port <sub>`, using `port.py`'s parsers.
- `-m rustconv.<module>`.

A line counts once per entry. "repo refs" counts the same patterns in tools/tests/docs
outside `tools/rustconv/`.

**Blind spots:**
- Transcripts that were deleted are missing.
- Calls made from inside tools (Python importing `rustconv.*`) are not command lines, so
  they are not counted. Only 4 files outside rustconv import it: `tools/gen_commacros.py`,
  `port_audit.py`, `lint_parity.py`, `cnt/farm.py`.

The script is at the bottom; re-run it with `python3 <script> <repo>`.

**Headline.** There are 81 entry points: 41 subcommands, 12 `port` subcommands and 28
`-m` modules.
- 25 ran in the last 30 days.
- 29 ran before that, but not since.
- 30 never appear at all.

The live core is:
- `port` (check/translate/hand/macros/cppapp/replay/fix/headers/oracle/data)
- `crate-repair`, `c_oracle`, `translate`, `profile_derive` and `estimate`
- a small tail: `c_data_port`, `kbd_layouts`, `flex_index`, `live_arm_audit`, `check`,
  `scan`, `com_vtables`, `split-plan`, `switch-extract`

```
declared subcommands: 41; port subcommands: 12; -m entry modules: 28
entry                                      all   30d       last repo refs  lanes
cmd:port                                  3687   549 2026-12-05         4  vibeos,vibeos-conformance,vibeos-fex,vibeos-graviton,vibeos-
port:check                                 758   100 2026-12-05         0  vibeos,vibeos-conformance,vibeos-fex,vibeos-graviton,vibeos-
port:translate                             650    95 2026-12-05         0  vibeos,vibeos-conformance,vibeos-fex,vibeos-graviton,vibeos-
cmd:crate-repair                           678    74 2026-12-05         1  vibeos,vibeos-conformance,vibeos-fex,vibeos-graviton,vibeos-
mod:c_oracle                               181    63 2026-12-05        11  vibeos-conformance,vibeos-msvcrt-homebrew,vibeos-rustconv-sp
port:hand                                  505    61 2026-12-05         0  vibeos,vibeos-conformance,vibeos-graviton,vibeos-msvcrt-home
port:macros                                257    38 2026-12-05         0  vibeos,vibeos-conformance,vibeos-fex,vibeos-graviton,vibeos-
cmd:translate                             1143    37 2026-12-04        12  vibeos-conformance,vibeos-msvcrt-homebrew,vibeos-research,vi
mod:profile_derive                         411    34 2026-12-05         5  vibeos,vibeos-conformance,vibeos-fex,vibeos-msvcrt-homebrew,
port:cppapp                                202    29 2026-12-05         0  vibeos-msvcrt-homebrew,vibeos-rustconv-speedrun,vibeos-smp,v
cmd:estimate                               154    18 2026-12-04         4  vibeos,vibeos-msvcrt-homebrew,vibeos-research,vibeos-rustcon
port:replay                                262    12 2026-12-05         0  vibeos-graviton,vibeos-msvcrt-homebrew,vibeos-research,vibeo
mod:c_data_port                             23    10 2026-12-05         1  vibeos-conformance,vibeos-fex,vibeos-rustconv-speedrun,vibeo
port:fix                                    81     7 2026-12-05         0  vibeos,vibeos-fex,vibeos-msvcrt-homebrew,vibeos-research,vib
mod:kbd_layouts                             28     7 2026-12-04         1  vibeos,vibeos-upstream-sync
port:headers                                69     5 2026-12-05         0  vibeos,vibeos-graviton,vibeos-msvcrt-homebrew,vibeos-rustcon
mod:flex_index                              18     4 2026-12-05         1  vibeos-rustconv-speedrun,vibeos-upstream-sync
mod:live_arm_audit                          24     3 2026-12-04         2  vibeos-msvcrt-homebrew
cmd:check                                   23     3 2026-11-29         3  vibeos-graviton,vibeos-integration,vibeos-research,vibeos-ru
cmd:scan                                    10     3 2026-11-07         3  vibeos-research,vibeos-shell32-com
port:oracle                                  7     2 2026-12-05         0  vibeos-rustconv-speedrun,vibeos-shell32-com
port:data                                   36     1 2026-12-05         0  vibeos,vibeos-conformance,vibeos-msvcrt-homebrew,vibeos-rust
mod:com_vtables                              2     1 2026-11-29         0  vibeos-rustconv-speedrun
cmd:split-plan                               1     1 2026-12-05         1  vibeos-conformance
cmd:switch-extract                           1     1 2026-12-05         1  vibeos-conformance
cmd:difftest-contract                       64     0 2026-11-01         3  vibeos-msvcrt-homebrew,vibeos-rustconv-speedrun
cmd:body-audit                              58     0 2026-10-08         0  vibeos-research
cmd:bank-audit                              50     0 2026-10-18         1  vibeos,vibeos-conformance,vibeos-msvcrt-homebrew,vibeos-rese
mod:export_audit                            47     0 2026-10-04         2  vibeos-research,vibeos-rustconv-speedrun,vibeos-upstream-syn
cmd:cpp-tu                                  44     0 2026-10-08         0  vibeos-shell32-com
cmd:shell32-tail-inventory                  41     0 2026-10-05         0  vibeos-shell32-com
cmd:cpp-com                                 24     0 2026-08-05         1  vibeos-shell32-com
cmd:candidate-check                         23     0 2026-07-25         5  vibeos-shell32-com
cmd:difftest-gen                            23     0 2026-07-26         0  vibeos-msvcrt-homebrew
mod:bank_drift                              12     0 2026-11-02         1  vibeos-conformance
cmd:hybrid-closure                          11     0 2026-08-04         0  vibeos-shell32-com
cmd:semdiff                                 11     0 2026-08-08         0  vibeos-research,vibeos-shell32-com
mod:cfg_gate                                10     0 2026-08-03         2  vibeos-research
cmd:resolve                                  8     0 2026-10-09         2  vibeos-msvcrt-homebrew,vibeos-research,vibeos-shell32-com,vi
mod:body_audit                               8     0 2026-09-27         0  vibeos-research
mod:island_adopt                             7     0 2026-07-26         0  vibeos-shell32-com
cmd:fn-alias-audit                           6     0 2026-10-17         0  vibeos-rustconv-speedrun
cmd:prompt                                   4     0 2026-07-14        13  vibeos-research
cmd:substrate-plan                           4     0 2026-07-25         3  vibeos-shell32-com
mod:shell32_tail_inventory                   4     0 2026-09-23         0  vibeos-shell32-com
cmd:dup-census                               3     0 2026-07-25         1  vibeos-shell32-com
port:bank-import                             3     0 2026-10-16         0  vibeos-rustconv-speedrun
cmd:objdiff                                  2     0 2026-09-26         7  vibeos-rustconv-speedrun
mod:hybrid_closure                           2     0 2026-09-26         1  vibeos-rustconv-speedrun,vibeos-shell32-com
mod:verify_ffi                               2     0 2026-07-18         3  vibeos-research
cmd:seh-classify                             1     0 2026-09-26         4  vibeos-rustconv-speedrun
cmd:seh-inventory                            1     0 2026-09-26         2  vibeos-rustconv-speedrun
cmd:submit                                   1     0 2026-07-16         9  vibeos-conformance
mod:vtbl_gen                                 1     0 2026-07-26         0  vibeos-research
cmd:batch                                    0     0          -         5  -
cmd:callout-annotate                         0     0          -         1  -
cmd:extern-audit                             0     0          -         4  -
cmd:gdi-locks                                0     0          -         1  -
cmd:pp                                       0     0          -         3  -
cmd:probe-migrate                            0     0          -        10  -
cmd:seh-belt                                 0     0          -         0  -
cmd:seh-llm-lower                            0     0          -         1  -
cmd:seh-rewrite                              0     0          -         1  -
cmd:shims                                    0     0          -         4  -
cmd:skeleton-check                           0     0          -         1  -
cmd:split-apply                              0     0          -         0  -
cmd:trace-catalog                            0     0          -         3  -
cmd:user-locks                               0     0          -         1  -
mod:anchor_candidate                         0     0          -         0  -
mod:anchor_lower                             0     0          -         0  -
mod:anchor_survey                            0     0          -         1  -
mod:cohort_runner                            0     0          -         1  -
mod:cost_ledger                              0     0          -         1  -
mod:difftest_contract                        0     0          -         0  -
mod:fix_constants                            0     0          -         0  -
mod:migrate_guards                           0     0          -         0  -
mod:migrate_guards_ts                        0     0          -         0  -
mod:pilot                                    0     0          -         0  -
mod:pilot_anchor                             0     0          -         0  -
mod:pilot_base64                             0     0          -         0  -
mod:pilot_repair                             0     0          -         0  -
mod:pilot_txt2nls                            0     0          -         0  -
mod:verify_abi                               0     0          -         3  -
port:port                                    0     0          -         0  -
```

## Script

```python
"""rustconv usage inventory: declared surface vs what sessions actually ran."""
import ast, json, os, re, sys, time, collections, pathlib
REPO = pathlib.Path(sys.argv[1]); NOW = time.time()
PKG = REPO / "tools/rustconv/rustconv"
# 1. declared subcommands of `python -m rustconv`
tree = ast.parse((PKG / "__main__.py").read_text())
declared = set()
for n in ast.walk(tree):
    if isinstance(n, ast.Call) and getattr(n.func, "attr", "") == "add_parser" and n.args and isinstance(n.args[0], ast.Constant):
        declared.add(n.args[0].value)
    # the dispatch table: every key is a runnable subcommand, add_parser or not (`port`)
    if isinstance(n, ast.Assign) and any(getattr(t, "id", "") == "commands" for t in n.targets) and isinstance(n.value, ast.Dict):
        declared |= {k.value for k in n.value.keys if isinstance(k, ast.Constant)}
port_tree = ast.parse((PKG / "port.py").read_text())
port_subs = {n.args[0].value for n in ast.walk(port_tree) if isinstance(n, ast.Call) and getattr(n.func, "attr", "") == "add_parser" and n.args and isinstance(n.args[0], ast.Constant)}
# 2. module entry points (python -m rustconv.X)
modules = sorted(p.stem for p in PKG.glob("*.py") if '__name__ == "__main__"' in p.read_text(errors="replace") and p.stem != "__main__")
# 3. invocations in transcripts
sub_rx = re.compile(r"(?:-m\s+rustconv|(?:^|[\s/;&|(])rustconv)\s+([a-z][\w-]*)")
mod_rx = re.compile(r"-m\s+rustconv\.([a-z_]\w*)")
counts = collections.Counter(); recent = collections.Counter(); lanes = collections.defaultdict(set); last = {}
def scan_cmd(cmd, ts, lane):
    if "rustconv" not in cmd: return
    found = [("cmd", m) for m in sub_rx.findall(cmd) if m in declared] + [("mod", m) for m in mod_rx.findall(cmd)]
    found += [("port", m) for m in re.findall(r"rustconv\s+port\s+([a-z][\w-]*)", cmd) if m in port_subs]
    for kind, name in set(found):
        key = f"{kind}:{name}"; counts[key] += 1; lanes[key].add(lane); last[key] = max(last.get(key, 0), ts)
        if NOW - ts < 30 * 86400: recent[key] += 1
def ts_of(v):
    try: return time.mktime(time.strptime(v[:19], "%Y-%m-%dT%H:%M:%S"))
    except Exception: return 0
for proj in pathlib.Path(os.path.expanduser("~/.claude/projects")).iterdir():
    lane = proj.name.replace("-home-curi-Projects-os-playground-", "")
    for f in proj.glob("*.jsonl"):
        for line in open(f, errors="replace"):
            if "rustconv" not in line or '"Bash"' not in line: continue
            try: d = json.loads(line)
            except Exception: continue
            for c in (d.get("message") or {}).get("content") or []:
                if isinstance(c, dict) and c.get("type") == "tool_use" and c.get("name") == "Bash":
                    scan_cmd(c.get("input", {}).get("command", ""), ts_of(d.get("timestamp", "")), lane)
for f in pathlib.Path(os.path.expanduser("~/.codex/sessions")).rglob("*.jsonl"):
    for line in open(f, errors="replace"):
        if "rustconv" not in line: continue
        try: d = json.loads(line)
        except Exception: continue
        p = d.get("payload") or {}
        if p.get("type") in ("function_call", "local_shell_call"):
            args = p.get("arguments") or json.dumps(p.get("action", {}))
            try: a = json.loads(args) if isinstance(args, str) else args
            except Exception: a = {"cmd": args}
            cmd = a.get("cmd") or a.get("command") or ""
            if isinstance(cmd, list): cmd = " ".join(cmd)
            scan_cmd(cmd, ts_of(d.get("timestamp", "")), "codex")
# 4. repo references outside rustconv itself
refs = collections.Counter()
for root in ["tools", "tests", "docs", "AGENTS.md", "vibeos-cli", "qemu"]:
    for p in (REPO / root).rglob("*") if (REPO / root).is_dir() else [REPO / root]:
        if not p.is_file() or "tools/rustconv" in str(p) or p.suffix not in {".py", ".sh", ".md", ".rs", ".toml", ".json", ""}: continue
        try: t = p.read_text(errors="replace")
        except Exception: continue
        for m in sub_rx.findall(t):
            if m in declared: refs[f"cmd:{m}"] += 1
        for m in mod_rx.findall(t): refs[f"mod:{m}"] += 1
rows = []
for key in sorted(set([f"cmd:{c}" for c in declared] + [f"mod:{m}" for m in modules] + [f"port:{m}" for m in port_subs]) | set(counts)):
    rows.append((key, counts[key], recent[key], time.strftime("%Y-%m-%d", time.localtime(last[key])) if key in last else "-", ",".join(sorted(lanes[key])) or "-", refs[key]))
rows.sort(key=lambda r: (-r[2], -r[1], r[0]))
print(f"declared subcommands: {len(declared)}; port subcommands: {len(port_subs)}; -m entry modules: {len(modules)}")
print(f"{'entry':40} {'all':>5} {'30d':>5} {'last':>10} {'repo refs':>9}  lanes")
for r in rows: print(f"{r[0]:40} {r[1]:5} {r[2]:5} {r[3]:>10} {r[5]:9}  {r[4][:60]}")
```

## Cut list for the 30 never-run entries (proposal, 2026-12-05: NOTHING deleted)

The 30 never-run entries checked against the code, not only the transcripts. Method: the
module import graph of `tools/rustconv/rustconv`, plus each `cmd_*` function's transitive
names in `__main__`. Reachability starts from every entry that HAS run, plus `port`.
Import-level reachability is an upper bound, so "reachable" means "a live path imports it",
not "a live path calls it". Each entry falls in one of four groups:

1. **Not real entries (3), so no cut.**
   - `port:port` is a parser artifact.
   - `mod:difftest_contract` implements `difftest-contract` (64 runs).
   - `mod:verify_abi` is a library: `abi_map` imports it, and live `postprocess` imports
     `abi_map`.
2. **CLI wrapper only (14 subcommands, ~530 lines of `cmd_*` plus their parsers).** Every
   backing module is imported by a live path, so the cut is the argparse entry and the
   `cmd_*` function. The modules stay.
   - The entries: batch, callout-annotate, extern-audit, gdi-locks, pp, probe-migrate,
     seh-belt, seh-llm-lower, seh-rewrite, shims, skeleton-check, split-apply,
     trace-catalog, user-locks.
   - `batch` and `seh-llm-lower` are PAID entry points that have never been called, which
     is the best reason to cut them.
   - No build step, CMake file or script calls any of them; the only mentions are in docs
     and `.claude/memory`.
3. **Whole modules with no live importer and no paid artifact (3 modules, 1553 lines).**
   - `migrate_guards` and `migrate_guards_ts`: the archived tooling-consolidation plan
     already calls them orphaned.
   - `fix_constants`: its docstring documents a `verify-constants` subcommand that no
     longer exists. Its only caller is `tests/test_verify_constants_ctlcode.py`, which
     would go with it.
4. **KEEP unless the user decides otherwise: the replay path of PAID artifacts (10 modules,
   2888 lines).**
   - The modules: pilot, pilot_anchor, pilot_base64, pilot_txt2nls, pilot_repair,
     cohort_runner, cost_ledger, anchor_candidate, anchor_lower, anchor_survey.
   - They are the speedrun host-pilot cluster. `pilot_repair` and `cohort_runner` replay
     purchases pinned under
     `vibeos-rustconv-speedrun/tools/rustconv/.responses/host-pilots/` (7 files, 168K).
     Deleting them would leave those purchases unreplayable.
   - The alternative is to move them into an `archive/` subpackage that is still
     importable, which keeps replay and shrinks the live surface. That needs the owner's
     OK.

## Redesign evidence map: where the fixes land (first pass, 2026-12-05)

The 80 non-merge commits touching `tools/rustconv/rustconv` since 2026-11-01, bucketed by
subject keyword. A commit can fall in several buckets. Subjects only: reading the commit
bodies is the next step.

| bucket | commits | representative |
|---|---|---|
| C++ (cppapp) | 18 | 978df86de0b COM base vptr at offset 0; 4607b924bc2 replay keeps added methods |
| flip / integration writes | 17 | 89a0938df49 re-port into a flipped TU; d0759b5649a oracle vs uncommitted flip |
| islands / ABI / layout | 15 | 8b3daeffe79 stop resolve's re-island loop; b0809088753 C++-declared vtables |
| profile_derive / cmake / live macros | 12 | 6e393ce8cf4 the host arm of CMAKE_CROSSCOMPILING is dead |
| replay / banks / staleness | 12 | 13a40a91e0c a hand bank judged by git history; 9f640d377d4 changed-C staleness |
| crate-repair / casts | 8 | 1c4b2871112 casts route to a local's alias |
| oracle / difftest | 5 | f1bf35be5f5 an oracle links another module's oracle |
| sealing | 4 | e381c6a1a3f the call seal sees file-scope #defines (false reject) |

What the map said from subjects alone: the weak joints are the deterministic STATE around the
LLM call, with 49 of 80 subjects keyword-matching four state buckets. That was a hypothesis.

### Second pass: commit bodies (2026-12-05)

Every body was read, and classified with categories derived from the bodies, not from the four
buckets above. Per-commit table and method: `rustconv-fix-root-causes.md`.
- 88 commits (one a duplicate patch of `d3df2505ec3`). Most bodies fix several unrelated things,
  so the unit is the DEFECT: **176 defects in 78 commits**.
- **Origin: 125 deterministic, 33 LLM, 13 LLM-from-bad-input** (an unlowered construct the model
  then papered over), 4 unclear, 1 the C itself. Deterministic outnumbers model-caused about
  2.7 to 1.
- The two fail differently. LLM defects are runtime logic errors, found by grading against the C
  (difftest, Wine suites). Deterministic defects are mostly refusals, link/configure breaks,
  error floods and silent reverts. The few that shipped crashes did so in bulk: a repair
  overwrote a correct sizeof (`680b8c05a67`), a postprocess dropped an SEH marker so the handler
  always ran (`c9d955c4b81`, 11 crypt32 encoders), wrong vptr layout (`978df86de0b`), stale
  hand banks resurrected (`c68995d2668`), a regex deleted 30 paid bodies per run (`d3df2505ec3`).
- **66 of 176 (a floor: counted only when the body names both sides) are one fact computed in two
  places that disagreed.** The facts re-derived inconsistently by 3+ commits, each a candidate
  for a single owner the rest of the pipeline queries:

  | fact | commits | re-derived by |
  |---|---|---|
  | module source list / target / flip state | 14 | profile_derive, c_oracle, port flip, `__main__.resolve_target`, macro_authority, c2rust_anchor, module_is_unicode, vs CMake + cargo_cell_gen |
  | type / constant definitions | 12 | bindgen island, c2rust output, model re-declarations, cppapp `cpp_classes.rs`, prelude_resolve consensus, atl_rust |
  | authoritative body copy | 10 | apply_hand (by name), translate bank (by text), replay (`Class__m` vs `Class::m`), C vs C++ staleness, prelude_resolve overwriting hand edits |
  | live `#if` arm | 10 | dead_regions, call_seal, live_arm_audit, two profile_derive audits, port macros, verify_c_signatures, vtbl_gen; the model too, as cppapp leaves `#if` unresolved |
  | calling convention | 8 | the model, i386 island copies in all-arch preludes, normalize_island_abi, several repair rules, integrate |
  | island header/define set | 6 | profile_derive vs `gen_driver_types.sh` arms, a copied `VENDOR_INCLUDE_ROOTS`, prelude aliases, resolve's re-island guard |
  | macro ownership | 5 | sdk_macros, fact_seal/clang facts, prelude_resolve, win32macros-rust, the kernel prelude |
  | sizeof pointer vs pointee | 3 | the model, pointer_depth / sizeof_restore |

- Sealing: one permuted sealed constant got through (`c9d955c4b81`); the seal falsely rejected
  correct output twice (`580a92d3c97`, `4d58390ea1f`, 9 bodies).

What this changes from the first pass: the hypothesis holds on DIRECTION and widens on scope.
Liveness (`#if` arms) and island ownership are confirmed; bank staleness generalizes to "which
copy is authoritative"; flip half-writes are one part of a larger "build graph view" problem
(22 defects). Calling convention and macro ownership are additional single-owner candidates.
The LLM's own error rate is real (33 + 13) but is already caught by the graders; the
deterministic state is where defects ship silently and in bulk. Redesign order follows the
table: a build-graph oracle (from CMake/cargo, not re-parsed) first, then one liveness
evaluator, then one body-authority store keyed by content.
