"""port resolve stops, loudly, when a linked static library is configured but not built.

In a `--headers-only` build dir libwine.a is a ninja target with no archive, so its exports
(ros_dbg_log, wine_dbg_sprintf, __wine_dbg_get_channel_flags) were invisible: resolve refused
them as header inlines, exited 0, and the lane carried hundreds of errors."""

from pathlib import Path

import pytest

from rustconv import port, prelude_resolve

NINJA = """\
rule CUSTOM
build sdk/lib/libwine/libwine.a: C_STATIC_LIBRARY_LINKER__wine sdk/lib/libwine/debug.c.obj
build sdk/lib/uuid/libuuid.a | ${cmake_ninja_workdir}sdk/lib/uuid/libuuid.a: X a.obj
build dll/win32/itss/itss.dll: C_SHARED_LIBRARY_LINKER y.obj
"""


def _tree(tmp_path: Path, built: set[str]) -> Path:
    mod = tmp_path / "dll" / "win32" / "itss"
    mod.mkdir(parents=True)
    (mod / "CMakeLists.txt").write_text(
        "target_link_libraries(itss_shims PRIVATE uuid wine notconfigured libntdll)\n"
    )
    bd = tmp_path / "build-amd64"
    (bd / "sdk" / "lib").mkdir(parents=True)
    (bd / "build.ninja").write_text(NINJA)
    for lib in built:
        p = bd / "sdk" / "lib" / lib / f"lib{lib}.a"
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_bytes(b"!<arch>\n")
    return mod


def test_configured_but_unbuilt_archives_are_named_with_their_ninja_target(tmp_path):
    mod = _tree(tmp_path, built={"uuid"})
    # `notconfigured` has no ninja target: no command to give, so it is not reported here
    # (the per-name refusal still lists it); `libntdll` is an import library.
    assert prelude_resolve.unbuilt_ninja_archives(mod, tmp_path) == [
        ("wine", "amd64", "sdk/lib/libwine/libwine.a")
    ]


def test_nothing_to_report_once_built(tmp_path):
    mod = _tree(tmp_path, built={"uuid", "wine"})
    assert prelude_resolve.unbuilt_ninja_archives(mod, tmp_path) == []


def test_resolve_fails_nonzero_with_the_exact_command(tmp_path, monkeypatch):
    _tree(tmp_path, built={"uuid"})
    monkeypatch.setattr(port, "REPO", tmp_path)
    with pytest.raises(port.PortError) as e:
        port._require_static_archives({"module_dir": "dll/win32/itss"})
    msg = str(e.value)
    assert "wine" in msg and "not built" in msg
    assert "cd build-amd64 && bash ../tools/canon-run.sh ninja sdk/lib/libwine/libwine.a" in msg


def test_stage_resolve_checks_before_it_resolves(tmp_path, monkeypatch):
    _tree(tmp_path, built={"uuid"})
    monkeypatch.setattr(port, "REPO", tmp_path)
    monkeypatch.setattr(port, "_ensure_integrated", lambda stem: None)
    monkeypatch.setattr(port, "load_state", lambda stem: {"module_dir": "dll/win32/itss"})

    def never(*_a, **_k):
        raise AssertionError("resolved with an incomplete export set")

    monkeypatch.setattr(port, "_stage_resolve_once", never)
    with pytest.raises(port.PortError, match=r"libwine\.a"):
        port.stage_resolve("itss")
