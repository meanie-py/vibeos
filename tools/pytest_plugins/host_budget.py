"""pytest-timeout with test-budget's contract: re-measure the host once, at expiry.

The flat `timeout = 300` is a wall-clock assertion that measures the host as much as the
code. On 2026-12-07 it failed real-compile tests (test_artifact_*, test_host_jobs' sccache,
dlltool) in three check-tooling runs at load ~105 on 24 CPUs; each passed alone. This
plugin takes over pytest-timeout's timer. When the timeout expires it reads the 1-minute
load average once, and if the host is oversubscribed (load per CPU above 1) it extends the
deadline ONCE by that factor. A real hang never finishes, so it still fails, just later; a
slow host passes; the failure message names the load it measured.

It also scales the timeout by how much the broker NARROWED this run: an aged `--cpus N`
ticket takes the slots that are free rather than block the queue (host-jobs
`granted_width`), and a nested job inherits the parent's width, so a compile-heavy test in
an 8-wide suite granted 1 slot runs its builds at 1/8 the width the 300 s was set for.

Mirrors tools/test-budget (the Rust tests' budget). Loaded by `vibeos-cli check-tooling`
with `-p host_budget`.
"""

import json
import os
import signal
import subprocess
import threading
from pathlib import Path

import pytest

# Never extend past this multiple of the configured timeout: a host at 10x is not a host a
# verdict should wait on.
MAX_FACTOR = 4.0


def demand_of(status: dict) -> float | None:
    """CPU weight of the broker's running and waiting tickets per CPU slot."""
    slots = status.get("cpu_slots")
    jobs = status.get("jobs")
    if not isinstance(slots, int) or slots <= 0 or not isinstance(jobs, list):
        return None
    live = ("active", "granted", "waiting")
    weight = sum(max(1, j.get("cpu_weight") or 1) for j in jobs if j.get("state") in live)
    return weight / slots


def broker_demand() -> float | None:
    """`demand_of` the repo's host-jobs broker, None when it is absent or errors.

    The load average cannot see a queue: the broker caps what runs, so the host reads about
    1.0 while 50-120 tickets wait. That is how seven codegen cases (real compiles, through
    the broker) hit 300 s together in one gate while a lane's full build ran
    (/tmp/vibeos-cli/20261215-130531-9UL42O-gate-i386+amd64+arm64).
    """
    broker = Path(__file__).resolve().parents[2] / ".cache/host-jobs/host-jobs"
    try:
        out = subprocess.run([broker, "--status"], capture_output=True, timeout=30, check=True)
        return demand_of(json.loads(out.stdout))
    except (OSError, subprocess.SubprocessError, ValueError):
        return None


def oversubscription() -> float:
    """Work per CPU right now, the larger of the host's load average and the broker's queued
    demand; 1.0 or less means the host is not the bottleneck."""
    try:
        load = os.getloadavg()[0] / max(1, os.cpu_count() or 1)
    except OSError:
        load = 1.0
    demand = broker_demand()
    return load if demand is None else max(load, demand)


def narrowing() -> float:
    """Requested / granted broker width (host-jobs exports both), 1.0 when not narrowed."""
    try:
        want = int(os.environ.get("VIBEOS_HOST_JOB_CPUS_REQUESTED", "0"))
        got = int(os.environ.get("VIBEOS_HOST_JOB_CPUS", "0"))
    except ValueError:
        return 1.0
    return want / got if want > got > 0 else 1.0


def extension(timeout: float, factor: float) -> float:
    """Extra seconds to grant a test whose `timeout` expired at `factor` oversubscription."""
    return timeout * (min(factor, MAX_FACTOR) - 1.0) if factor > 1.0 else 0.0


@pytest.hookimpl(tryfirst=True)
def pytest_timeout_set_timer(item, settings):
    import pytest_timeout

    if settings.timeout <= 0:
        return None
    timeout = settings.timeout * narrowing()
    method = settings.method
    if method == "signal" and threading.current_thread() is not threading.main_thread():
        method = "thread"
    state = {"extended": False}

    def expired() -> float:
        """Seconds more to wait, or 0 to fail now."""
        if state["extended"]:
            return 0.0
        state["extended"] = True
        factor = oversubscription()
        more = extension(timeout, factor)
        if more:
            item.config.get_terminal_writer().line(
                f"[host_budget] {item.nodeid}: {timeout:.0f}s expired at {factor:.2f} "
                f"load or broker demand per CPU; re-measured, extending {more:.0f}s once"
            )
        return more

    if method == "signal":

        def handler(signum, frame):
            __tracebackhide__ = True
            more = expired()
            if more:
                signal.setitimer(signal.ITIMER_REAL, more)
                return
            pytest_timeout.timeout_sigalrm(item, settings)

        def cancel():
            signal.setitimer(signal.ITIMER_REAL, 0)
            signal.signal(signal.SIGALRM, signal.SIG_DFL)

        signal.signal(signal.SIGALRM, handler)
        signal.setitimer(signal.ITIMER_REAL, timeout)
    else:
        timers: list[threading.Timer] = []

        def fire():
            more = expired()
            if more:
                arm(more)
                return
            pytest_timeout.timeout_timer(item, settings)

        def arm(seconds: float):
            t = threading.Timer(seconds, fire)
            t.name = f"host_budget {item.nodeid}"
            t.daemon = True
            timers.append(t)
            t.start()

        def cancel():
            for t in list(timers):
                t.cancel()

        arm(timeout)
    item.cancel_timeout = cancel
    return True
