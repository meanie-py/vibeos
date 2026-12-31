"""An xdist suite takes the CPU slots its broker job gains while it runs.

`host-jobs --grow` lets a job started on fewer slots than it asked for take free ones later,
and records them in its ticket (VIBEOS_HOST_JOB_TICKET). `pytest -n N` fixes its workers at
the start, so a suite started on one slot stayed on one: tests/qemu/cli ran 1,251 tests on a
single worker for 9 min 24 s on 2026-12-22. This plugin starts one more worker per slot gained.

xdist (3.8.0) takes late workers already, because it replaces crashed ones. The plugin uses the
same internals as `DSession._clone_node`; test_host_grow.py pins them. Only the default
`--dist load` gives late workers tests. Pass a small `--maxschedchunk` with it: by default the
first workers are handed a quarter of the suite up front, which a later worker cannot take.

`--workers-per-slot N` is for a suite that mostly waits (on timers, sockets, child processes):
while it is narrower than it asked to be, it runs N workers per slot, up to the width it asked
for. On a full host a slot rarely comes free, and tests/qemu/cli kept its one slot 56% busy.

The other way round it tells the broker how many slots it has work for (VIBEOS_HOST_JOB_USES), and
the job gives back what it gained beyond that: near the end of a suite a new worker costs more
than it takes over, and the workers finish one after the other.
"""

import json
import os
import threading
import time
from pathlib import Path

import pytest

EVERY = 1.0
#: Before the first test has said anything about their length, a new worker needs this many left.
UNMEASURED = 40


def width_of(ticket: Path) -> int:
    """The slots the job holds now; 0 when the ticket is gone or caught half written."""
    try:
        width = json.loads(ticket.read_text())["cpu_weight"]
    except (OSError, ValueError, KeyError, TypeError):
        return 0
    return width if isinstance(width, int) else 0


class Grow:
    def __init__(self, ticket: Path, per_slot: int, most: int, uses: Path | None):
        self.ticket, self.per_slot, self.most, self.uses = ticket, per_slot, most, uses
        self.stop = threading.Event()
        self.dsession = None
        self.count = 0
        self.told = None
        self.began = time.monotonic()
        #: What a worker costs before its first test: it imports and collects the whole suite.
        self.startup = None
        self.running: dict[str, float] = {}
        self.done, self.spent = 0, 0.0

    @pytest.hookimpl(tryfirst=True)
    def pytest_runtestloop(self, session: pytest.Session) -> None:
        """Before xdist's own loop, and after it has set up the first workers."""
        self.dsession = session.config.pluginmanager.getplugin("dsession")
        if self.dsession is None:  # not an xdist run
            return
        self.count = len(self.dsession.nodemanager.specs)
        # xdist calls `worker_<event>` on the session's own thread: workers are started there,
        # and the thread below only ever posts an event.
        self.dsession.worker_grow = self.grow
        self.dsession.queue.put(("grow", {"width": self.count}))
        threading.Thread(target=self.watch, name="host-grow", daemon=True).start()

    def pytest_sessionfinish(self) -> None:
        self.stop.set()

    @pytest.hookimpl(optionalhook=True)
    def pytest_xdist_node_collection_finished(self) -> None:
        if self.startup is None:
            self.startup = time.monotonic() - self.began

    def pytest_runtest_logstart(self, nodeid: str) -> None:
        self.running[nodeid] = time.monotonic()

    def pytest_runtest_logreport(self, report: pytest.TestReport) -> None:
        self.spent += report.duration
        if report.when == "teardown":
            self.running.pop(report.nodeid, None)
            self.done += 1

    def watch(self) -> None:
        width = self.count
        while not self.stop.wait(EVERY):
            # 0 is a ticket caught half written: the width it had still holds.
            width = width_of(self.ticket) or width
            self.dsession.queue.put(("grow", {"width": width}))

    def worth_it(self) -> bool:
        """Would one more worker take over more than it costs? By the mean test so far, the
        running ones included, or a suite of long tests would look like one of short ones."""
        d = self.dsession
        if d.sched.collection is None:  # still collecting
            return True
        left, ran = len(d.sched.pending), self.done + len(self.running)
        if not ran or self.startup is None:
            return left >= UNMEASURED
        now = time.monotonic()
        mean = (self.spent + sum(now - t for t in self.running.values())) / ran
        return left * mean > self.startup * (len(d._active_nodes) + 1)

    def grow(self, width: int) -> None:
        import execnet

        d = self.dsession
        want = max(width, min(width * self.per_slot, self.most))
        more = not d.shuttingdown and self.worth_it()
        while more and self.count < want:
            node = d.nodemanager.setup_node(execnet.XSpec("popen"), d.queue.put)
            d._active_nodes.add(node)
            self.count += 1
            more = self.worth_it()
        self.tell(self.most if more else -(-len(d._active_nodes) // self.per_slot))

    def tell(self, slots: int) -> None:
        """The slots this suite has work for, replaced whole: the broker reads it at any time."""
        if self.uses is None or slots == self.told:
            return
        try:
            tmp = self.uses.with_suffix(".uses-new")
            tmp.write_text(str(slots))
            tmp.replace(self.uses)
            self.told = slots
        except OSError:
            pass  # the job keeps its slots, as it did before there was this file


def pytest_addoption(parser: pytest.Parser) -> None:
    parser.addoption("--workers-per-slot", type=int, default=1, help="see host_grow.py")


def pytest_configure(config: pytest.Config) -> None:
    if hasattr(config, "workerinput"):
        return
    # Taken out of the environment: a lint or a nested suite started by a test would otherwise
    # widen on slots this suite already uses.
    ticket = os.environ.pop("VIBEOS_HOST_JOB_TICKET", None)
    uses = os.environ.pop("VIBEOS_HOST_JOB_USES", None)
    if ticket:
        most = int(os.environ.get("VIBEOS_HOST_JOB_CPUS_REQUESTED", "0"))
        per_slot = config.getoption("--workers-per-slot")
        grow = Grow(Path(ticket), per_slot, most, Path(uses) if uses else None)
        config.pluginmanager.register(grow, "host-grow-session")
