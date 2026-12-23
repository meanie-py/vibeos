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
"""

import json
import os
import threading
from pathlib import Path

import pytest

EVERY = 1.0
#: A new worker imports and collects the whole suite before its first test. With fewer tests
#: than this left to hand out, it would cost more than it takes over.
WORTH_IT = 40


def width_of(ticket: Path) -> int:
    """The slots the job holds now; 0 when the ticket is gone or caught half written."""
    try:
        width = json.loads(ticket.read_text())["cpu_weight"]
    except (OSError, ValueError, KeyError, TypeError):
        return 0
    return width if isinstance(width, int) else 0


class Grow:
    def __init__(self, ticket: Path, per_slot: int, most: int):
        self.ticket, self.per_slot, self.most = ticket, per_slot, most
        self.stop = threading.Event()
        self.dsession = None
        self.count = 0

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

    def watch(self) -> None:
        seen = self.count
        while not self.stop.wait(EVERY):
            width = width_of(self.ticket)
            if width > seen:
                seen = width
                self.dsession.queue.put(("grow", {"width": width}))

    def grow(self, width: int) -> None:
        import execnet

        d = self.dsession
        want = max(width, min(width * self.per_slot, self.most))
        while self.count < want and not d.shuttingdown:
            if d.sched.collection is not None and len(d.sched.pending) < WORTH_IT:
                return
            node = d.nodemanager.setup_node(execnet.XSpec("popen"), d.queue.put)
            d._active_nodes.add(node)
            self.count += 1


def pytest_addoption(parser: pytest.Parser) -> None:
    parser.addoption("--workers-per-slot", type=int, default=1, help="see host_grow.py")


def pytest_configure(config: pytest.Config) -> None:
    if hasattr(config, "workerinput"):
        return
    # Taken out of the environment: a lint or a nested suite started by a test would otherwise
    # widen on slots this suite already uses.
    ticket = os.environ.pop("VIBEOS_HOST_JOB_TICKET", None)
    if ticket:
        most = int(os.environ.get("VIBEOS_HOST_JOB_CPUS_REQUESTED", "0"))
        grow = Grow(Path(ticket), config.getoption("--workers-per-slot"), most)
        config.pluginmanager.register(grow, "host-grow-session")
