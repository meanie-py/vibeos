"""Source + binary lint runners with baseline-diff (plan §20.3).

Gate = zero NEW findings vs a checked-in baseline (tools/lint-baseline/<tool>.txt),
never absolute zero — the tree carries known pre-existing findings. Advisory
(warn) in `build`'s auto-check; blocking-on-NEW only under `check --strict`.
"""

from __future__ import annotations

import json
import os
import re
import shutil
import subprocess
import sys
import time
from collections.abc import Iterable
from pathlib import Path

from tools import build_infra_compat

from . import hostlock, rustlints
from .artifacts import Run, Stage

BASELINE_DIR = "tools/lint-baseline"


def _shellcheck_bin() -> str | None:
    b = shutil.which("shellcheck")
    if b:
        return b
    # venv bin dir (shellcheck-py installs here; not necessarily on PATH when
    # invoked via the wrapper's explicit interpreter)
    cand = Path(sys.executable).parent / "shellcheck"
    if cand.exists():
        return str(cand)
    try:
        import shellcheck_py  # type: ignore

        if shellcheck_py.__file__:
            cand = Path(shellcheck_py.__file__).parent / "resources" / "shellcheck"
            if cand.exists():
                return str(cand)
    except Exception:
        pass
    return None


# Stage verdicts are native: tools/vibeos-lint/src/verdict.rs owns what a finding is
# (summary tallies are not), finding identity (line-drift immune, multiset), scanner
# errors, the stage status each case earns, and baseline capture. This module runs the
# scanners and records stages; it does not judge them.
_TOOL_REPO = Path(__file__).resolve().parents[3]
# Bound at import: tests that fake `rustlints.ensure` for SCANNER runs must not also
# replace the binary that judges them.
_ensure_runner = rustlints.ensure


def _verdicts(repo: Path, op: str, items: list[dict]):
    """One native verdict request. The binary comes from THIS checkout; `repo` is only the
    data root (baselines, and the prefix stripped from scanner output)."""
    runner = _ensure_runner(_TOOL_REPO)
    with subprocess.Popen(
        [str(runner), "--root", str(repo), "--verdicts"],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    ) as proc:
        out, err = proc.communicate(json.dumps({"op": op, "items": items}))
    if proc.returncode:
        raise RuntimeError(
            err.strip().removeprefix("FATAL: ")
            or f"vibeos-lint --verdicts exited {proc.returncode}"
        )
    return json.loads(out)


def _completed(cp: subprocess.CompletedProcess) -> dict:
    return {"returncode": cp.returncode, "stdout": cp.stdout or "", "stderr": cp.stderr or ""}


def _scanner_error(cp: subprocess.CompletedProcess, findings_from: str) -> bool:
    """Crashes outrank partial/baselined output: the scan never completed."""
    item = {**_completed(cp), "findings_from": findings_from}
    return bool(_verdicts(_TOOL_REPO, "scanner_error", [item])[0])


def _lint_stage(
    run: Run,
    repo: Path,
    name: str,
    cmd: list[str],
    *,
    cwd: Path | None = None,
    strict: bool,
    findings_from: str = "stdout",
    by_exit_code: bool = False,
    cp: subprocess.CompletedProcess | None = None,
    new_fail: bool | None = None,
) -> Stage:
    """Run one lint (unless `cp` already holds its finished process) and record the native
    verdict. NEW findings vs baseline fail when `new_fail` (default: `strict`); `strict`
    alone governs coverage — a missing tool, a scanner exiting without findings.
    `by_exit_code` judges arch-specific binary lints by their own exit status."""
    kind = {"NOCHECK": "nocheck", "MISSING": "missing"}.get(cmd[0], "run")
    item: dict = {
        "kind": kind,
        "name": name,
        "strict": strict,
        "findings_from": findings_from,
        "by_exit_code": by_exit_code,
    }
    if new_fail is not None:
        item["new_fail"] = new_fail
    if kind == "run":
        if cp is None:
            cp = run.run(cmd, cwd=cwd or repo, stage=f"lint:{name}")
        item.update(_completed(cp))
    verdict = _verdicts(repo, "classify", [item])[0]
    if verdict.get("classification"):
        run.classification = verdict["classification"]
    return run.add(
        Stage(
            name,
            exit=verdict.get("exit", 0),
            status=verdict["status"],
            detail=verdict["detail"],
            salient=verdict["salient"],
        )
    )


def _ruff_bin() -> str | None:
    """ruff from the venv beside this interpreter (check-tooling's), or None."""
    ruff = Path(sys.executable).parent / "ruff"
    return str(ruff) if ruff.is_file() else None


def _ruff_cmd(repo: Path) -> list[str]:
    """The ruff stage's command for the legacy path; the native plugin (vibeos-lint
    `ruff`) derives the same roots from tooling_checks.json and runs it in the gate."""
    ruff = _ruff_bin()
    plan_file = repo / "tools/vibeos-test/src/tooling_checks.json"
    if ruff is None or not plan_file.is_file():
        # No ruff, or no roots to lint, is coverage lost, not "nothing to do": fail loud.
        return ["MISSING"]
    plan = json.loads(plan_file.read_text())
    tools = sorted(str(p.relative_to(repo)) for p in (repo / "tools").glob("*.py"))
    return [ruff, "check", "--quiet", "--output-format=concise", *plan["_RUFF_ROOTS"], *tools]


_REGISTRY_ORDER: list[str] | None = None


def registry_order() -> list[str]:
    """Every source rule in check's stage order: the native registry (`rules::registry()`,
    whose comments carry each rule's design history), from THIS checkout's binary."""
    global _REGISTRY_ORDER
    if _REGISTRY_ORDER is None:
        runner = _ensure_runner(_TOOL_REPO)
        cp = subprocess.run(
            [str(runner), "--list-rules"], capture_output=True, text=True, check=True
        )
        _REGISTRY_ORDER = cp.stdout.split()
    return list(_REGISTRY_ORDER)


def source_lint_specs(repo: Path) -> list[tuple]:
    """(name, cmd, findings_from) for every source lint. Single source of truth
    shared by run_source_lints and write_baselines.

    Every rule is native and runs in one shared vibeos-lint invocation; the order is the
    registry's. shellcheck keeps its two non-running states, which deserve OPPOSITE
    verdicts: "no shell sources to lint" (NOCHECK) is genuinely nothing to do, while
    "shellcheck is not installed" (MISSING) is coverage silently lost and must be loud
    (see _lint_stage)."""
    sc = _shellcheck_bin()
    sh_files = [*(repo / "qemu").glob("*.sh"), *(repo / "qemu" / "lib").glob("*.sh")]
    specs = []
    for name in registry_order():
        if name == "shellcheck" and (sc is None or not sh_files):
            specs.append((name, ["MISSING"] if sc is None else ["NOCHECK"], "stdout"))
        else:
            specs.append((name, [rustlints.SENTINEL, name], "stdout"))
    return specs


# Audited CLI paths read Rust sources only and prune Cargo output before traversal.
# Build independence alone is insufficient: excluded directories must never be
# entered while builds mutate them. test_gate_source_partitions audits scandir.
# Everything not explicitly audited stays deferred, including new scanners.
# See docs/engineering/build-system.md#fleet-verification-migration for input contracts.
EARLY_SOURCE_CHECKS = frozenset(
    {
        "scan_invented_constants",
        "scan_extern_decl_drift",
        "scan_octal_literals",
        "scan_byte_step_one",
        "scan_loop_invariant_cond",
        "scan_type_alias_contradictions",
        "scan_irql_balance",
        "scan_ob_refcount",
        "scan_rawdylib_linkname",
    }
)


def source_partition_specs(repo: Path, phase: str) -> list[tuple]:
    """Disjoint, exhaustive views of the original commands; unknown work waits."""
    if phase not in ("source-early", "source-deferred"):
        raise ValueError(f"unknown source partition: {phase}")
    specs = source_lint_specs(repo)
    names = [name for name, _, _ in specs]
    if len(names) != len(set(names)) or EARLY_SOURCE_CHECKS - set(names):
        raise ValueError("source inventory has duplicate names or missing audited checks")
    early = phase == "source-early"
    return [spec for spec in specs if (spec[0] in EARLY_SOURCE_CHECKS) == early]


def lint_jobs() -> int:
    """Use available host CPUs; an explicit job budget overrides detection."""
    available = len(os.sched_getaffinity(0)) if hasattr(os, "sched_getaffinity") else os.cpu_count()
    raw = os.environ.get("VIBEOS_LINT_JOBS")
    n = int(raw) if raw else (available or 1)
    if n < 1:
        raise ValueError("VIBEOS_LINT_JOBS must be positive")
    return n


def _configure_stale(repo: Path, build: Path) -> str | None:
    """Why `build`'s build.ninja describes a previous configure, or None (ninja.rs)."""
    return build_infra_compat.call("ninja_configure_stale", {"build": build}, root=repo)


def _newer_count(why: str) -> str:
    m = re.search(r"older than (\d+)", why)
    return m.group(1) if m else "some"


#: How long check waits for a running build to regenerate a stale build dir it owns. A
#: build regenerates before any compile edge, so this covers its admission wait plus cmake.
OWNER_REGEN_WAIT_S = float(os.environ.get("VIBEOS_CHECK_REGEN_WAIT", "300"))
_REGEN_POLL_S = 2.0


def _own_or_wait(repo: Path, build: Path) -> tuple[int | None, str | None]:
    """(`build`'s lock, None), or what its owner did meanwhile: (None, None) once it is fresh,
    (None, why it is still stale) on timeout. The lock is tried every time: its owner may end
    without regenerating anything, and a `host-status` looking at it holds it for a moment."""
    deadline = time.monotonic() + OWNER_REGEN_WAIT_S
    while True:
        fd = hostlock.acquire_build_dir(build, timeout=0, arch=build.name[len("build-") :])
        if fd is not None:
            return fd, None
        why = _configure_stale(repo, build)
        if why is None or time.monotonic() >= deadline:
            return None, why
        time.sleep(_REGEN_POLL_S)


def refresh_stale_configures(run: Run, repo: Path) -> bool:
    """Regenerate any of this tree's build.ninja that predates its cmake inputs, before a
    scanner reads it. False when one could not be refreshed.

    After a master merge that touched a CMakeLists.txt, every scanner that reads a build dir
    (clib_recipes_fresh, the cell and media manifests) refuses the stale configure, and they
    used to do it one by one: 143 identical FATALs over minutes, then a SCANNER_ERROR whose
    fix was a command every lane had to remember. That is the same regeneration any build
    runs first, so check runs it now -- once per dir, named in its own stage.

    Never against a build: the dir's lock is tried WITHOUT waiting. A build that holds it
    regenerates that dir itself, first thing (the gate's early scanners run beside its
    builds), so check waits for THAT regeneration, bounded, instead of running its own. It
    used to record the skip as `ok` and go on, and then every scanner that reads the dir
    refused the same stale configure and the run still ended SCANNER_ERROR, under a stage
    that said all was well. When the owner has not regenerated it in time, that dir's stage
    fails with the reason, once."""
    ok = True
    for manifest in sorted(repo.glob("build-*/build.ninja")):
        build = manifest.parent
        if _configure_stale(repo, build) is None:
            continue
        fd, why = _own_or_wait(repo, build)
        if fd is None:
            name = f"reconfigure:{build.name}"
            if why is None:
                run.add(Stage(name, status="ok", detail="regenerated by the build that owns it"))
                continue
            ok = False
            run.add(
                Stage(
                    name,
                    status="fail",
                    detail=(
                        f"a running build owns {build.name} and had not regenerated it after "
                        f"{OWNER_REGEN_WAIT_S:g}s; every scanner reading it would refuse. "
                        "Re-run check once that build is past its configure."
                    ),
                    salient=[why],
                )
            )
            continue
        try:
            # A build may have finished reconfiguring it while we looked.
            why = _configure_stale(repo, build)
            if why is None:
                continue
            name = f"reconfigure:{build.name}"
            cp = run.run(
                ["bash", str(repo / "tools/canon-run.sh"), "ninja", "build.ninja"],
                cwd=build,
                env=dict(os.environ),
                stage=name,
            )
            after = _configure_stale(repo, build)
        finally:
            hostlock.release(fd)
        fresh = cp.returncode == 0 and after is None
        ok &= fresh
        out = (cp.stdout or "") + (cp.stderr or "")
        run.add(
            Stage(
                name,
                exit=cp.returncode,
                status="ok" if fresh else "fail",
                detail=f"refreshed ({_newer_count(why)} cmake inputs were newer)"
                if fresh
                else "still stale after regeneration",
                salient=[]
                if fresh
                else [after or "", *[ln for ln in out.splitlines() if ln.strip()][-4:]],
            )
        )
    return ok


def run_source_lints(
    run: Run,
    repo: Path,
    *,
    strict: bool,
    only: set[str] | None = None,
    new_fail: bool | None = None,
) -> None:
    """Execute the scanners CONCURRENTLY, then classify them in spec order.

    The scanners are independent read-only passes over the source tree, each
    graded against its own baseline file, so running them at the same time cannot
    change any verdict — only the wall clock. It was 48% of a build: 54 stages,
    851.6s summed against an 852.2s span (summed == span is what proves it was
    serial), single-threaded on a 24-core host.

    ONLY the subprocesses overlap. Every mutation of `run` — stage order, and the
    SCANNER_ERROR classification — stays serial and in `specs` order, so the
    artifact is byte-identical to the serial run and a scanner cannot win a race
    to set the verdict."""
    source_only = only is not None and bool(only) and only <= EARLY_SOURCE_CHECKS
    if not source_only and not refresh_stale_configures(run, repo):
        # Every build-dir reader would refuse the same stale configure; say it once.
        run.classification = "SCANNER_ERROR"
        return
    specs = source_lint_specs(repo)
    if only is not None:
        unknown = only - {name for name, _, _ in specs}
        if not only or unknown:
            raise ValueError(f"empty or unknown scanner selection: {sorted(unknown)}")
    todo = [(n, c, s) for n, c, s in specs if only is None or n in only]
    # NOCHECK/MISSING never spawn anything; they are classified in phase 2 alone.
    ported = [n for n, c, _ in todo if c[0] == rustlints.SENTINEL]
    runnable = [
        (n, c) for n, c, _ in todo if c[0] not in ("NOCHECK", "MISSING", rustlints.SENTINEL)
    ]
    done: dict[str, subprocess.CompletedProcess] = {}
    workers = min(lint_jobs(), len(runnable) + bool(ported))
    if workers > 1:
        from concurrent.futures import ThreadPoolExecutor

        # Threads, not processes: each worker blocks in subprocess.run, which holds
        # no GIL, and `Run.run` already serialises its own log writes under a lock.
        with ThreadPoolExecutor(max_workers=workers) as pool:
            shared = (
                pool.submit(
                    rustlints.run_many,
                    repo,
                    ported,
                    lambda cmd: run.run(cmd, cwd=repo, stage="lint:vibeos-lint"),
                )
                if ported
                else None
            )
            futures = {
                name: pool.submit(run.run, cmd, cwd=repo, stage=f"lint:{name}")
                for name, cmd in runnable
            }
            for name, fut in futures.items():
                done[name] = fut.result()
            if shared is not None:
                done.update(shared.result())
    else:
        if ported:
            done.update(
                rustlints.run_many(
                    repo, ported, lambda cmd: run.run(cmd, cwd=repo, stage="lint:vibeos-lint")
                )
            )
        for name, cmd in runnable:
            done[name] = run.run(cmd, cwd=repo, stage=f"lint:{name}")
    for name, cmd, src in todo:
        _lint_stage(
            run,
            repo,
            name,
            cmd,
            strict=strict,
            findings_from=src,
            cp=done.get(name),
            new_fail=new_fail,
        )
    _headline_shared_fatal(run, ported, done)


def _headline_shared_fatal(
    run: Run, ported: list[str], done: dict[str, subprocess.CompletedProcess]
) -> None:
    """One FATAL in the shared vibeos-lint run fails EVERY ported scanner with it: ~170
    SCANNER_ERROR stages, each repeating the same four-line tail, buried the line that
    said why (a missing build-<arch>, a sticky configure refused by
    generated_manifests_fresh). Say it once, LAST, and in summary.json: the scanners keep
    their stages (each still names the cause in its detail) but drop the repeated tail,
    and a final `scanner-cause` stage carries it."""
    failed = [done[n] for n in ported if n in done and done[n].returncode]
    if len(failed) < 2 or len(failed) != len(ported):
        return
    errors = {cp.stderr for cp in failed}
    if len(errors) != 1:
        return
    text = errors.pop()
    cause = next(
        (ln.strip() for ln in text.splitlines() if ln.strip().startswith("FATAL:")),
        text.strip().splitlines()[-1] if text.strip() else "shared scanner failed",
    )
    names = set(ported)
    failed_stages = [s for s in run.stages if s.name in names and s.status == "fail"]
    if not failed_stages:
        # The scanners' own stages say nothing failed (a caller that grades them itself, as
        # the partition-inventory test does): there is no buried cause to headline.
        return
    for stage in failed_stages:
        stage.salient = []
    run.extra["scanner_error_cause"] = cause
    run.add(
        Stage(
            "scanner-cause",
            exit=failed[0].returncode,
            status="fail",
            detail=f"{len(failed)} scanners did not run",
            salient=[cause],
        )
    )


def lint_tool_names(repo: Path) -> set[str]:
    """Every source-lint tool name (for --update-baseline validation)."""
    return {name for name, _, _ in source_lint_specs(repo)}


def write_baselines(repo: Path, only: set[str] | None = None) -> dict:
    """Capture current findings into tools/lint-baseline/<name>.txt so the gate becomes
    'zero NEW vs baseline' (plan §20.3).

    `only` restricts the rewrite to those tool names. The blanket rewrite (only=None) is a
    footgun once the gate BLOCKS on lints: re-blessing every baseline to accept ONE
    intended change silently accepts any unrelated regression that drifted in alongside.

    The native capture refuses the WHOLE update, before writing any file, if any scan did
    not complete. Returns {name: {"count", "added", "removed"}} so the caller can print
    the exact delta being blessed — blessing a NEW finding is never silent."""
    specs = source_lint_specs(repo)
    ported = [n for n, c, _ in specs if c[0] == rustlints.SENTINEL and (only is None or n in only)]
    shared = (
        rustlints.run_many(
            repo,
            ported,
            lambda cmd: subprocess.run(cmd, cwd=repo, capture_output=True, text=True, timeout=600),
        )
        if ported
        else {}
    )
    items = []
    for name, cmd, src in specs:
        if (only is not None and name not in only) or cmd[0] in ("MISSING", "NOCHECK"):
            continue
        try:
            cp = (
                shared[name]
                if name in shared
                else subprocess.run(cmd, cwd=repo, capture_output=True, text=True, timeout=600)
            )
        except (OSError, subprocess.SubprocessError):
            continue
        items.append({"name": name, "findings_from": src, **_completed(cp)})
    return _verdicts(repo, "capture", items)


def run_committed_drift_guard(run: Run, repo: Path, arch: str | None = None) -> None:
    """Guard the cmake-off committed fallbacks (ks*.inc / cflags / .res / widl
    `.rs`) against silent staleness.

    Those artifacts are committed so a cargo build needs no cmake, but they are
    NOT regenerated on a normal build — so an upstream change (a `.template.h`,
    `.rc`, `.spec`/`.idl`, or cmake flags) silently staleens the committed copy
    while the configured cmake build stays green (it uses the fresh copy). Only a
    cmake-off build would then diverge. The native `committed_drift` plugin
    regenerates each from the configured `build-<arch>/` and byte-compares; this
    stage surfaces a DRIFT as a gate failure. Self-skips per artifact when the
    build dir / inputs are absent (so it never blocks a tree without builds)."""
    # Generator implementations remain their authorities; Rust owns comparisons.
    cp = rustlints.run_binary(
        repo,
        arch or "all",
        ["committed_drift"],
        lambda cmd: run.run(cmd, cwd=repo, stage="lint:committed_drift:shared"),
    )["committed_drift"]
    _record_committed_drift(run, cp)


def _record_committed_drift(run: Run, cp: subprocess.CompletedProcess) -> None:
    tail = (cp.stdout or "").strip().splitlines()
    summary = next((ln.strip() for ln in reversed(tail) if " OK," in ln), "")
    if cp.returncode == 0:
        if "0 OK," in summary and "skipped" in summary:
            run.add(Stage("committed_drift", status="skip", detail="no build dir"))
            return
        # A per-artifact SKIP is NOT a pass — it means that fallback was never
        # verified, and folding it into a ✓ is exactly how one goes stale unseen.
        # Real case (2026-07-15): svcctl_s.arm64.rs sat stale vs the generator
        # because NOTHING ever builds services.exe on arm64, so this checker had
        # always self-skipped it and the stage stayed green. The moment the build
        # dir had the inputs, it caught the drift instantly. Report unverified
        # artifacts as WARN (visible, non-blocking) rather than silence.
        m = re.search(r"(\d+) skipped", summary)
        if m and int(m.group(1)) > 0:
            skipped = [ln.strip() for ln in tail if "SKIP" in ln.upper()]
            run.add(
                Stage(
                    "committed_drift",
                    exit=0,
                    status="warn",
                    detail=f"{summary} — skipped artifacts are UNVERIFIED, not OK",
                    salient=skipped[:5],
                )
            )
            return
        run.add(Stage("committed_drift", exit=0, status="ok", detail=summary or "no drift"))
        return
    run.add(Stage("committed_drift", exit=cp.returncode, status="fail", detail=summary or "DRIFT"))


# Binary lints whose finding is a boot that cannot succeed, so a non-strict (warm) build
# FAILS on them instead of warning. freeldr_size: an image over MAX_FREELDR_PE_SIZE
# bug-checks every BIOS boot in MmCheckFreeldrImageFile; as a WARN it rode a lane's
# warm builds 2.5K over the ceiling until smoke:amd64-bios caught it at the gate.
ALWAYS_STRICT_BINARY = frozenset({"freeldr_size", "boot_drivers_installed", "wow64_layer_binding"})


def _not_built(run: Run, arch: str, names: Iterable[str], *, strict: bool) -> None:
    """The post-link rules of an arch that is not built (cli_check.rs `not_built`): a
    failure when the arch was to be judged, unless the gate says its build failed."""
    kernel = f"build-{arch}/{rustlints.built_image(arch)}"
    unbuilt = arch in os.environ.get("VIBEOS_GATE_UNBUILT", "").split(",")
    for name in names:
        if not strict:
            run.add(Stage(name, status="skip", detail=f"no {kernel}"))
        elif unbuilt:
            run.add(Stage(name, status="skip", detail=f"the gate's {arch} build failed"))
        else:
            detail = f"no {kernel}: nothing was judged. fix: ./vibeos-cli build --arch {arch}"
            run.add(Stage(name, exit=2, status="fail", detail=detail))


def run_strict_binary_lints(run: Run, repo: Path, arch: str) -> None:
    """The strict-only post-link rules (rustlints.STRICT_BINARY_RULES), which `check
    --strict --scope arch` runs and build's post-build step does not. The native door
    overlaps them with the shared invocation; this fallback runs them after it."""
    if not (repo / f"build-{arch}" / rustlints.built_image(arch)).is_file():
        _not_built(run, arch, rustlints.STRICT_BINARY_RULES, strict=True)
        return
    names: list[str] = list(rustlints.STRICT_BINARY_RULES)
    results = rustlints.run_binary(
        repo, arch, names, lambda cmd: run.run(cmd, cwd=repo, stage="lint:binary:strict")
    )
    for name in names:
        cp = results[name]
        run.log(cp.stdout + cp.stderr, header=f"native binary lint: {name}")
        _lint_stage(
            run, repo, name, [rustlints.SENTINEL, name], strict=True, by_exit_code=True, cp=cp
        )


def run_binary_lints(run: Run, repo: Path, arch: str, *, strict: bool, asked: bool = False) -> None:
    """Run post-link plugins in one native invocation with shared binary facts.

    Preserve architecture exclusions and the existing per-stage exit-code policy.
    `asked`: `check --strict` was told to judge this arch, so no kernel image is a failure.
    """
    if not (repo / f"build-{arch}" / rustlints.built_image(arch)).is_file():
        _not_built(run, arch, rustlints.BINARY_RULES, strict=asked)
        return
    names = rustlints.binary_names(arch)
    results = rustlints.run_binary(
        repo,
        arch,
        names,
        lambda cmd: run.run(cmd, cwd=repo, stage="lint:binary:shared"),
    )
    for name in rustlints.BINARY_RULES:
        if name not in results:
            reason = "amd64-only scan" if name == "scan_export_thunks" else "i386-only scan"
            if name in rustlints.KERNEL_RULES and not rustlints.has_kernel(arch):
                reason = "this arch has no kernel"
            run.add(Stage(name, status="skip", detail=reason))
            continue
        cp = results[name]
        run.log(cp.stdout + cp.stderr, header=f"native binary lint: {name}")
        _lint_stage(
            run,
            repo,
            name,
            [rustlints.SENTINEL, name],
            strict=strict or name in ALWAYS_STRICT_BINARY,
            by_exit_code=True,
            cp=cp,
        )
