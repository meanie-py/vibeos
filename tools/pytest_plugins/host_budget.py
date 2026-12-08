"""pytest-timeout with test-budget's contract: re-measure the host once, at expiry.

The flat `timeout = 300` is a wall-clock assertion that measures the host as much as the
code. On 2026-12-07 it failed real-compile tests (test_artifact_*, test_host_jobs' sccache,
dlltool) in three check-tooling runs at load ~105 on 24 CPUs; each passed alone. This
plugin takes over pytest-timeout's timer. When the timeout expires it reads the 1-minute
load average once, and if the host is oversubscribed (load per CPU above 1) it extends the
deadline ONCE by that factor. A real hang never finishes, so it still fails, just later; a
slow host passes; the failure message names the load it measured.

Mirrors tools/test-budget (the Rust tests' budget). Loaded by `vibeos-cli check-tooling`
with `-p host_budget`.
"""

import os
import signal
import threading

import pytest

# Never extend past this multiple of the configured timeout: a host at 10x is not a host a
# verdict should wait on.
MAX_FACTOR = 4.0


def oversubscription() -> float:
    """Runnable work per CPU right now; 1.0 or less means the host is not the bottleneck."""
    try:
        load = os.getloadavg()[0]
    except OSError:
        return 1.0
    return load / max(1, os.cpu_count() or 1)


def extension(timeout: float, factor: float) -> float:
    """Extra seconds to grant a test whose `timeout` expired at `factor` oversubscription."""
    return timeout * (min(factor, MAX_FACTOR) - 1.0) if factor > 1.0 else 0.0


@pytest.hookimpl(tryfirst=True)
def pytest_timeout_set_timer(item, settings):
    import pytest_timeout

    if settings.timeout <= 0:
        return None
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
        more = extension(settings.timeout, factor)
        if more:
            item.config.get_terminal_writer().line(
                f"[host_budget] {item.nodeid}: {settings.timeout:.0f}s expired at "
                f"{factor:.2f} load/CPU; re-measured, extending {more:.0f}s once"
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
        signal.setitimer(signal.ITIMER_REAL, settings.timeout)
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

        arm(settings.timeout)
    item.cancel_timeout = cancel
    return True
