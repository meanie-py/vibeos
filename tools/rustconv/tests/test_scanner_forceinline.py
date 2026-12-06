"""A FORCEINLINE before a pointer to an unknown type is rescanned, never silently dropped."""

from rustconv.scanner import scan_file

_SRC = (
    "FORCEINLINE PURB NTAPI UcxUrbFromXrb( _In_ UcxXrbPreamble* Xrb)\n"
    "{\n    return (PURB)(Xrb + 1);\n}\n\n"
    "FORCEINLINE UcxXrbPreamble* NTAPI UcxXrbFromUrb( _In_ PURB Urb)\n"
    "{\n    return (UcxXrbPreamble*)Urb - 1;\n}\n"
)


def test_the_lost_body_is_found_and_the_parsed_one_keeps_its_text(tmp_path):
    p = tmp_path / "clientxrb_h.hpp"
    p.write_text(_SRC)
    scan = scan_file(p)
    names = [f.name for f in scan.functions]
    assert sorted(names) == ["UcxUrbFromXrb", "UcxXrbFromUrb"]
    assert scan.unextracted == []
    kept = next(f for f in scan.functions if f.name == "UcxUrbFromXrb")
    found = next(f for f in scan.functions if f.name == "UcxXrbFromUrb")
    # Each scanned function as the plain scan would have produced it: only the rescued
    # one went through the rewrite.
    plain = tmp_path / "only.hpp"
    plain.write_text(_SRC.split("\n\n")[0] + "\n")
    assert repr(kept) == repr(next(iter(scan_file(plain).functions)))
    assert found.return_type is None or "UcxXrbPreamble" in str(found.return_type)
