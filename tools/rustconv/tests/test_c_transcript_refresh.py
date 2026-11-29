"""refresh_c_transcript: a hand re-port's transcript follows the C it now ports."""

from pathlib import Path

from rustconv.assembler import c_transcript_lines, refresh_c_transcript


def test_the_transcript_is_replaced_and_the_rust_around_it_kept(tmp_path: Path) -> None:
    rs = tmp_path / "x.rs"
    rs.write_text(
        "fn a() {}\n\n\n"
        + "\n".join(c_transcript_lines("int old(void);\n\nint x;"))
        + "\nfn tail() {}\n"
    )
    assert refresh_c_transcript(rs, "int new(void);")
    text = rs.read_text()
    assert text.startswith("fn a() {}\n\n\n")
    assert "// int new(void);" in text and "old" not in text
    assert text.count("// ORIGINAL C SOURCE") == 1 and text.rstrip().endswith("fn tail() {}")


def test_a_file_without_a_transcript_is_left_alone(tmp_path: Path) -> None:
    rs = tmp_path / "x.rs"
    rs.write_text("fn a() {}\n")
    assert not refresh_c_transcript(rs, "int new(void);")
    assert rs.read_text() == "fn a() {}\n"


def test_trailing_blanks_in_the_c_do_not_reach_the_rs(tmp_path: Path) -> None:
    rs = tmp_path / "x.rs"
    rs.write_text("fn a() {}\n\n\n" + "\n".join(c_transcript_lines("int x;")) + "\n")
    assert refresh_c_transcript(rs, "    else \n    {")
    assert all(line == line.rstrip() for line in rs.read_text().splitlines())
