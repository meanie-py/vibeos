"""tools/pytest_plugins/host_grow.py: an xdist suite widens with its broker ticket.

Real pytest runs, because the plugin leans on xdist internals: an xdist that stops giving late
workers tests must fail here, not just leave every suite quietly narrow.
"""

import json
import os
import subprocess
import sys
from pathlib import Path

PLUGINS = Path(__file__).resolve().parent

# Each test records its worker. Test 5 stands in for the broker: it widens the ticket, first
# leaving it half written, as a reader can catch it. Later tests then wait for the workers that
# should come, so a loaded host makes this slow, never wrong.
SUITE = """
import os, time
import pytest

@pytest.mark.parametrize("i", range(160))
def test_one(i):
    assert "VIBEOS_HOST_JOB_TICKET" not in os.environ
    assert "VIBEOS_HOST_JOB_USES" not in os.environ
    ticket = os.environ["TOY_TICKET"]
    if i == 5:
        with open(ticket, "w") as f:
            f.write('{"cpu_we')
        time.sleep(1.2)
        with open(ticket, "w") as f:
            f.write('{"cpu_weight":' + os.environ["TOY_WIDTH"] + "}")
    log = os.environ["TOY_LOG"]
    with open(log, "a") as f:
        f.write(f"{i} {os.environ['PYTEST_XDIST_WORKER']}\\n")
    end = time.monotonic() + 120
    while i > 5 and time.monotonic() < end:
        with open(log) as f:
            if len({line.split()[1] for line in f}) >= int(os.environ["TOY_WORKERS"]):
                break
        time.sleep(0.1)
"""

# Fewer tests than a new worker used to need, and long ones: the suite is worth three workers. Its
# last test waits until the suite has said that one slot is enough.
LONG = """
import os, time
import pytest

@pytest.mark.parametrize("i", range(18))
def test_one(i):
    log, uses = os.environ["TOY_LOG"], os.environ["TOY_USES"]
    with open(log, "a") as f:
        f.write(f"{i} {os.environ['PYTEST_XDIST_WORKER']}\\n")
    if i == 0:
        with open(os.environ["TOY_TICKET"], "w") as f:
            f.write('{"cpu_weight":3}')
    end = time.monotonic() + 120
    while time.monotonic() < end:
        with open(log) as f:
            rows = [line.split() for line in f]
        with open(uses) as f:
            said = f.read()
        if i == 17:
            if said == "1":
                return
        elif len({worker for _, worker in rows}) >= 3:
            return
        time.sleep(0.05)
    raise AssertionError(f"{rows} {said}")
"""


def run(
    tmp_path: Path,
    width: int,
    ticketed: bool = True,
    per_slot: int = 1,
    most: int = 8,
    suite: str = SUITE,
) -> tuple[list[int], set[str]]:
    """The toy suite started on one worker: the tests that ran, and the workers that ran them."""
    (tmp_path / "test_toy.py").write_text(suite)
    ticket, log = tmp_path / "ticket", tmp_path / "log"
    ticket.write_text(json.dumps({"cpu_weight": 1}))
    env = {k: v for k, v in os.environ.items() if not k.startswith(("PYTEST_", "VIBEOS_HOST"))}
    env |= {"PYTHONPATH": str(PLUGINS), "TOY_TICKET": str(ticket), "TOY_LOG": str(log)}
    env["TOY_WIDTH"] = str(width)
    env["TOY_WORKERS"] = str(min(width * per_slot, most) if ticketed else 1)
    env["VIBEOS_HOST_JOB_CPUS_REQUESTED"] = str(most)
    env["TOY_USES"] = str(tmp_path / "uses")
    if ticketed:
        env["VIBEOS_HOST_JOB_TICKET"] = str(ticket)
        env["VIBEOS_HOST_JOB_USES"] = env["TOY_USES"]
    argv = "-m pytest -q -p no:cacheprovider -p host_grow -n 1 --maxschedchunk 4 test_toy.py"
    argv += f" --workers-per-slot {per_slot}"
    done = subprocess.run(
        [sys.executable, *argv.split()],
        cwd=tmp_path,
        env=env,
        capture_output=True,
        text=True,
        timeout=280,
    )
    assert done.returncode == 0, done.stdout + done.stderr
    rows = [line.split() for line in log.read_text().splitlines()]
    return sorted(int(i) for i, _ in rows), {worker for _, worker in rows}


def test_new_slots_become_workers_and_every_test_runs_once(tmp_path):
    ran, workers = run(tmp_path, width=3)
    assert ran == list(range(160))
    assert len(workers) == 3, workers


def test_a_ticket_that_does_not_widen_adds_no_worker(tmp_path):
    ran, workers = run(tmp_path, width=1)
    assert ran == list(range(160)) and len(workers) == 1


def test_without_a_ticket_the_width_is_fixed(tmp_path):
    ran, workers = run(tmp_path, width=3, ticketed=False)
    assert ran == list(range(160)) and len(workers) == 1


def test_a_waiting_suite_runs_more_workers_per_slot_up_to_its_width(tmp_path):
    (tmp_path / "a").mkdir()
    (tmp_path / "b").mkdir()
    ran, workers = run(tmp_path / "a", width=1, per_slot=2)
    assert ran == list(range(160)) and len(workers) == 2, workers
    ran, workers = run(tmp_path / "b", width=2, per_slot=2, most=3)
    assert ran == list(range(160)) and len(workers) == 3, workers


def test_a_few_long_tests_get_workers_and_the_last_one_gives_the_slots_back(tmp_path):
    (tmp_path / "uses").write_text("")
    ran, workers = run(tmp_path, width=3, suite=LONG)
    assert ran == list(range(18))
    assert len(workers) == 3, workers
