"""`port macros --dry-run` must leave the prelude as it found it (d3dwine, 2026-12-09)."""

from pathlib import Path

from rustconv.port import _file_untouched


def test_a_dry_run_undoes_what_ran_inside(tmp_path: Path):
    p = tmp_path / "prelude.rs"
    p.write_text("// hand edit\n")
    with _file_untouched(p, True):
        p.write_text("// moved above the block\n")
    assert p.read_text() == "// hand edit\n"


def test_a_real_run_keeps_its_writes(tmp_path: Path):
    p = tmp_path / "prelude.rs"
    p.write_text("a\n")
    with _file_untouched(p, False):
        p.write_text("b\n")
    assert p.read_text() == "b\n"


def test_an_error_inside_a_dry_run_still_restores(tmp_path: Path):
    p = tmp_path / "prelude.rs"
    p.write_text("a\n")
    try:
        with _file_untouched(p, True):
            p.write_text("b\n")
            raise RuntimeError
    except RuntimeError:
        pass
    assert p.read_text() == "a\n"
