"""host_budget extends an expired timeout once, only on an oversubscribed host."""

import host_budget
import pytest

pytest_plugins = "pytester"


def test_broker_demand_counts_running_and_waiting_weight_per_slot():
    status = {
        "cpu_slots": 18,
        "jobs": [
            {"state": "active", "cpu_weight": 4},
            {"state": "granted"},
            {"state": "waiting", "cpu_weight": 8},
            {"state": "waiting"},
            {"state": "exited", "cpu_weight": 8},
        ],
    }
    assert host_budget.demand_of(status) == 14 / 18
    assert host_budget.demand_of({"cpu_slots": 0, "jobs": []}) is None
    assert host_budget.demand_of({"jobs": []}) is None


def test_a_queued_broker_extends_a_host_whose_load_looks_idle(monkeypatch):
    monkeypatch.setattr(host_budget.os, "getloadavg", lambda: (0.0, 0.0, 0.0))
    monkeypatch.setattr(host_budget, "broker_demand", lambda: 4.5)
    assert host_budget.oversubscription() == 4.5


def test_an_idle_host_gets_no_extension():
    assert host_budget.extension(300, 0.5) == 0
    assert host_budget.extension(300, 1.0) == 0


def test_an_oversubscribed_host_gets_its_factor_capped():
    assert host_budget.extension(300, 2.0) == 300
    assert host_budget.extension(300, 100.0) == 300 * (host_budget.MAX_FACTOR - 1)


@pytest.mark.parametrize("method", ["signal", "thread"])
def test_a_hang_still_fails_after_the_one_extension(pytester, method):
    pytester.makepyfile(
        """
        import time
        def test_hang():
            time.sleep(30)
        """
    )
    pytester.makeconftest(
        "import host_budget\nhost_budget.oversubscription = lambda: 2.0\n"
    )
    result = pytester.runpytest_subprocess(
        "-p", "host_budget", "--timeout", "1", "--timeout-method", method
    )
    result.stdout.fnmatch_lines(["*extending 1s once*"])
    assert result.ret != 0


def test_a_narrowed_grant_scales_the_timeout(monkeypatch):
    monkeypatch.setenv("VIBEOS_HOST_JOB_CPUS_REQUESTED", "8")
    monkeypatch.setenv("VIBEOS_HOST_JOB_CPUS", "2")
    assert host_budget.narrowing() == 4.0
    # Granted what it asked for, or no broker at all: unscaled.
    monkeypatch.setenv("VIBEOS_HOST_JOB_CPUS", "8")
    assert host_budget.narrowing() == 1.0
    monkeypatch.delenv("VIBEOS_HOST_JOB_CPUS_REQUESTED")
    assert host_budget.narrowing() == 1.0


def test_a_narrowed_run_waits_longer_before_failing(pytester, monkeypatch):
    # 1 s configured, granted 1 of 20 slots: a 2 s test passes, where unscaled it would fail.
    # With 1 of 3, a loaded host used up the one second between them (2026-12-24).
    pytester.makepyfile("import time\ndef test_slow():\n    time.sleep(2)\n")
    pytester.makeconftest("import host_budget\nhost_budget.oversubscription = lambda: 1.0\n")
    monkeypatch.setenv("VIBEOS_HOST_JOB_CPUS_REQUESTED", "20")
    monkeypatch.setenv("VIBEOS_HOST_JOB_CPUS", "1")
    result = pytester.runpytest_subprocess("-p", "host_budget", "--timeout", "1")
    assert result.ret == 0, result.stdout.str()
