"""The copyright notice at the top of translated Rust: rustconv reads past it and has it written."""

from __future__ import annotations

from pathlib import Path

import pytest

from rustconv import notices
from rustconv.assembler import AssemblyClobberError, _guard_assembly_target

NOTICE = "// Copyright A\n//\n// Translated to Rust from a/b.c\n\n"


def test_after_skips_the_notice_and_nothing_else():
    body = "// rustconv-assembly: whole-tu\nfn a() {}\n"
    assert notices.after(NOTICE + body) == body
    assert notices.after("\ufeff" + NOTICE.replace("\n", "\r\n") + body) == body
    for text in (body, "//! " + NOTICE, "fn a() {}\n" + NOTICE, "// x\n\n" + NOTICE):
        assert notices.after(text) == text


def test_the_clobber_guard_reads_the_marker_below_the_notice(tmp_path):
    out = tmp_path / "x.rs"
    out.write_text(NOTICE + "// rustconv-assembly: class:X\nfn a() {}\n")
    with pytest.raises(AssemblyClobberError, match="was assembled from `class:X`"):
        _guard_assembly_target(out, "whole-tu")
    _guard_assembly_target(out, "class:X")
    # The marker counts at the top only, not in the C at the end of the file.
    out.write_text(NOTICE + "fn a() {}\n// rustconv-assembly: class:X\n")
    _guard_assembly_target(out, "whole-tu")
    with pytest.raises(AssemblyClobberError, match="no assembly marker"):
        _guard_assembly_target(out, "class:X")


def test_only_files_in_the_crates_from_c_in_the_tree_get_one(tmp_path, monkeypatch):
    ran: list[list[str]] = []
    monkeypatch.setattr(notices.subprocess, "run", lambda cmd, **_: ran.append(cmd[1:]))
    rs, c = tmp_path / "sdk/lib/rust/x-rust/src/x.rs", tmp_path / "dll/x.c"
    assert notices.add(tmp_path, rs, [c])
    assert ran == [["rust-notices", "--add", "sdk/lib/rust/x-rust/src/x.rs", "dll/x.c"]]
    assert not notices.add(tmp_path, tmp_path / "staging/x.rs", [c])
    assert not notices.add(tmp_path, Path("/elsewhere/x.rs"), [c])
    assert not notices.add(tmp_path, rs, [tmp_path / ".cache/port/x_h.hpp"])
    assert len(ran) == 1
