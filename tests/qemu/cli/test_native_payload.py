"""Shipping native payload policies exercised through real adapter I/O fixtures."""

from __future__ import annotations

import contextlib
import socketserver
import threading
from pathlib import Path
from types import SimpleNamespace
from typing import Any, cast

import pytest

from tests.qemu import test_payload as payload


class VM:
    def __init__(self, root: Path, pixels=()):
        self.work_dir = self.artifact_dir = root
        self._boot_output = "done VERDICT=PASS\n"
        self.pixels = iter(pixels)
        self.commands = []
        self.qmp = self
        self.running = True
        self.sleeps = []
        self.config = type("Config", (), {"payload_hostfwd_port": 0, "echo_hostfwd_port": 0})()
        self.net_host = "127.0.0.1"

    def serial_output(self, timeout):
        # A quiet guest after its marker: launch() now keeps reading for a post-marker
        # BUGCHECK (payload-postmark), and this fake printed everything at boot.
        return ""

    def screendump(self, path):
        Path(path).write_bytes(b"P6\n1 1\n255\n" + bytes([next(self.pixels)] * 3))

    def execute(self, command, **arguments):
        self.commands.append((command, arguments))
        return {"return": {"running": self.running}}


@pytest.fixture
def vm(tmp_path, monkeypatch):
    instance = VM(tmp_path)
    monkeypatch.setattr(payload, "time", SimpleNamespace(sleep=instance.sleeps.append))
    return instance


def test_render_gate_reads_the_captured_pixels_and_refuses_a_static_frame(vm):
    spec = {"test": {"renders": {"settle": 3, "gap": 2}}}
    vm.pixels = iter([0, 255])
    payload.test_payload_renders(vm, "amd64", "demo", spec, cast(Any, None))
    assert vm.sleeps == [3, 2]
    vm.pixels = iter([0, 0])
    with pytest.raises(AssertionError, match="nothing is animating"):
        payload.test_payload_renders(vm, "amd64", "demo", spec, cast(Any, None))


def test_input_gate_sends_down_up_events_and_checks_survival(vm):
    vm.pixels = iter([0, 255, 0, 0])
    spec = {"test": {"input": {"drive": [{"keys": ["esc", "ret"]}], "settle": 0}}}
    payload.test_payload_input_reaches_app(vm, "amd64", "demo", spec, cast(Any, None))
    keys = [
        a["events"][0]["data"]
        for op, a in vm.commands
        if op == "input-send-event" and a["events"][0]["type"] == "key"
    ]
    assert [k["key"]["data"] for k in keys] == ["esc", "esc", "ret", "ret"]
    assert [k["down"] for k in keys] == [True, False, True, False]
    assert vm.commands[-1][0] == "query-status"
    assert len([op for op, _ in vm.commands if op == "input-send-event"]) == 41


def test_input_retry_uses_on_retry_and_failure_captures_evidence(vm, monkeypatch):
    vm.pixels = iter([0, 255, 0, 255, 0, 0])
    spec = {
        "test": {
            "input": {
                "focus": "none",
                "drive": [{"keys": ["ret"]}],
                "on_retry": [{"keys": ["esc"]}],
                "retries": 2,
            }
        }
    }
    payload.test_payload_input_reaches_app(vm, "amd64", "demo", spec, cast(Any, None))
    events = [
        a["events"][0]["data"]["key"]["data"] for op, a in vm.commands if op == "input-send-event"
    ]
    assert events == ["ret", "ret", "esc", "esc", "ret", "ret"]
    vm.running = False
    vm.pixels = iter([0, 255, 0, 0])
    with pytest.raises(AssertionError, match="no longer running"):
        payload.test_payload_input_reaches_app(vm, "amd64", "demo", spec, cast(Any, None))


def test_unknown_drive_and_qmp_errors_are_loud(vm):
    with pytest.raises(AssertionError, match="unknown drive"):
        payload._run_drive(vm, [{"typo": 1}])
    vm.execute = lambda *_a, **_kw: {"error": {"desc": "input rejected"}}
    with pytest.raises(AssertionError, match="input rejected"):
        payload._send_key(vm, "ret")


def test_launch_honors_the_payload_own_verdict_and_rejects_unknown_graders(vm):
    # post_marker_secs 0: the post-marker BUGCHECK watch runs on the wall clock, and this
    # fake guest answers serial reads instantly, so it would spin out its idle window.
    quiet = {"launch_marker": "done", "post_marker_secs": 0}
    payload._launch(vm, "amd64", "demo", {"test": {**quiet, "pass_marker": "VERDICT=PASS"}})
    with pytest.raises(AssertionError, match="lacks"):
        payload._launch(vm, "amd64", "demo", {"test": {**quiet, "pass_marker": "other verdict"}})
    with pytest.raises(ValueError, match="unknown payload grader"):
        payload._launch(
            vm, "amd64", "demo", {"test": {"launch_marker": "done", "grader": "typo.py"}}
        )


class HTTPHandler(socketserver.StreamRequestHandler):
    def handle(self):
        path = self.rfile.readline().split()[1].decode()
        while self.rfile.readline() not in (b"\r\n", b"\n", b""):
            pass
        state = cast(Any, self.server).state
        with state["lock"]:
            state["requests"] += 1
            requests = state["requests"]
        if path == "/status":
            body = f"requests={0 if state['counter_wrong'] else requests} alive=1".encode()
        elif path.startswith("/data"):
            size = int(path.split("=")[1])
            body = bytes(((i * 7 + 13) & 255) for i in range(size))
            if state["corrupt"]:
                body = b"wrong"
        else:
            body = b"hello"
        self.wfile.write(b"HTTP/1.0 200 OK\r\n\r\n" + body)


@contextlib.contextmanager
def server():
    class Server(socketserver.ThreadingTCPServer):
        allow_reuse_address = True
        daemon_threads = True
        state: dict[str, Any]

    with Server(("127.0.0.1", 0), HTTPHandler) as instance:
        instance.state = {
            "requests": 0,
            "lock": threading.Lock(),
            "corrupt": False,
            "counter_wrong": False,
        }
        worker = threading.Thread(target=instance.serve_forever, daemon=True)
        worker.start()
        try:
            yield instance
        finally:
            instance.shutdown()
            worker.join(timeout=5)


def test_hammer_checks_bytes_counters_and_guest_survival(vm):
    spec = {
        "test": {
            "net": True,
            "tcp_hammer": {"threads": 3, "requests": 5, "data_sizes": [1, 512, 4096]},
        }
    }
    with server() as instance:
        vm.config.payload_hostfwd_port = instance.server_address[1]
        payload.test_payload_tcp_hammer(vm, "amd64-net", "httpd", spec)
        assert instance.state["requests"] == 16
        assert vm.commands[-1][0] == "query-status"
        instance.state["corrupt"] = True
        with pytest.raises(AssertionError, match="body mismatch"):
            payload.test_payload_tcp_hammer(vm, "amd64-net", "httpd", spec)
        instance.state["corrupt"] = False
        instance.state["counter_wrong"] = True
        with pytest.raises(AssertionError, match="phantom successes"):
            payload.test_payload_tcp_hammer(vm, "amd64-net", "httpd", spec)


SERIAL_6LC7FL = Path(__file__).parent / "data" / "modrun-6Lc7Fl-arm64.serial"


class ReplayVM(VM):
    """A guest whose serial is a saved run: `_boot_output` is what the boot fixture holds,
    and the stream hands out the rest once, as serial reads after `loadvm ready` would."""

    def __init__(self, root: Path, boot: str, stream: str):
        super().__init__(root)
        self._boot_output = boot
        self.stream = [stream]

    def serial_output(self, timeout):
        return self.stream.pop() if self.stream else ""


def _live_verdict(tmp_path: Path, boot: str, stream: str) -> str | None:
    spec = {"test": {"launch_marker": "[MODRUN] done", "grader": "modrun", "post_marker_secs": 0}}
    try:
        vm = cast(Any, ReplayVM(tmp_path, boot, stream))
        payload._launch(vm, "arm64", "modrun", spec)
    except AssertionError as error:
        return str(error)
    return None


def test_modrun_live_grade_matches_the_saved_serial_6Lc7Fl(tmp_path, monkeypatch):
    # 20261206-071053-6Lc7Fl: the boot fixture's copy ended just before modrun's first
    # case, `savevm ready` caught the guest further on, and the drain after `loadvm ready`
    # resumed at the Rust variant. Live: "ipconfig.plain: c: not on the media"; the saved
    # serial regraded PASS. save_snapshot now returns the boot output it drained up to the
    # snapshot and vm.py adopts it, so live and post-hoc read the same bytes.
    from tools.payloads.modrun import modrun

    monkeypatch.setenv("MODRUN_SUITES", "ipconfig")
    text = SERIAL_6LC7FL.read_text()
    boot_end = text.index("[MODRUN] case ipconfig.plain")
    snapshot = text.index("[MODRUN] start ipconfig.plain rust")
    _, failures = modrun.grade(text, "arm64")
    posthoc = None if not failures else "\n".join(failures)

    # As the harness now hands it over: boot output through the snapshot, then the stream.
    fixed = _live_verdict(tmp_path, text[:snapshot], text[snapshot:])
    assert (fixed is None) == (posthoc is None), (fixed, posthoc)

    # The old hand-over (the wait_for_boot copy, then the post-loadvm stream) lost the
    # window between them: the run's exact live failure, so this test can tell them apart.
    stale = _live_verdict(tmp_path, text[:boot_end], text[snapshot:])
    assert stale is not None and "ipconfig.plain: c: not on the media" in stale, stale


def test_save_snapshot_adopts_the_native_boot_output():
    from tests.qemu.vm import QemuVM

    vm = cast(Any, object.__new__(QemuVM))
    vm._boot_output = "boot marker\n"
    vm._call = lambda op, **kw: "boot marker\n[MODRUN] case x variants=2\n"
    QemuVM.save_snapshot(vm, "ready")
    assert vm._boot_output.endswith("[MODRUN] case x variants=2\n")


def test_a_refused_snapshot_keeps_the_serial_it_drained():
    """WHPX cannot savevm; the text printed since the boot marker is drained by then."""
    from tests.qemu.vm import QemuVM

    def call(op, **kw):
        if op == "save_snapshot":
            raise RuntimeError("savevm failed: State blocked")
        assert op == "handles"
        return {"boot_output": "boot marker\n[ZLIBSPEED] done PASS 0\n"}

    vm = cast(Any, object.__new__(QemuVM))
    vm._boot_output = "boot marker\n"
    vm._call = call
    with pytest.raises(RuntimeError, match="State blocked"):
        QemuVM.save_snapshot(vm, "ready")
    assert vm._boot_output.endswith("[ZLIBSPEED] done PASS 0\n")


def test_checks_a_payload_does_not_declare_are_skipped_before_setup():
    """Each test that is set up rewinds the VM, so a check with nothing to do must not get
    that far. The launch check always does: without it, nothing would boot."""

    def skipped(test):
        return {p.id: bool(p.marks) for p in payload.payload_params(test, ["httpd", "doom"])}

    specs = {n: payload.load_spec(n)["test"] for n in ("httpd", "doom")}
    for test, section in payload.OPTIONAL_CHECKS.items():
        assert hasattr(payload, test)
        assert skipped(test) == {n: not t.get(section) for n, t in specs.items()}
    assert skipped("test_payload_launched") == {"httpd": False, "doom": False}
    assert not skipped("test_payload_tcp_hammer")["httpd"]
    assert skipped("test_payload_tcp_hammer")["doom"]
