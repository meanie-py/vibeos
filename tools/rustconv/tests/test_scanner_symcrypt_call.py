"""SymCrypt's `SYMCRYPT_CALL` convention macro (rsaenh's implglue.c).

Unknown to the convention table, tree-sitter-c misparsed
`void SYMCRYPT_CALL SymCryptRsaSelftest( void ) {}` as a declaration plus a parenthesised
declarator, so the function left the translation plan and translate refused the TU.

It is cdecl in THIS tree on every arch: the header's i386 branch would make it __fastcall,
but without __WINE_PE_BUILD symcrypt_internal.h defines SYMCRYPT_IGNORE_PLATFORM and takes
the generic branch, where it is empty (`clang -E` of implglue.c on i386 shows no attribute).
Mapping it to fastcall made the i386 callbacks the vendored library calls cdecl
`extern "fastcall"` -- caught before the flip.
"""

from __future__ import annotations

from pathlib import Path

from rustconv.conventions import KW_TO_CONV
from rustconv.scanner import scan_file


def test_symcrypt_call_bodies_are_scanned(tmp_path: Path) -> None:
    src = tmp_path / "implglue.c"
    src.write_text(
        "void * SYMCRYPT_CALL SymCryptCallbackAlloc( SIZE_T size )\n{\n    return 0;\n}\n\n"
        "void SYMCRYPT_CALL SymCryptRsaSelftest( void )\n{\n}\n\n"
        "SYMCRYPT_ERROR SYMCRYPT_CALL SymCryptRsaSignVerifyPct( const SYMCRYPT_RSAKEY *key )\n"
        "{\n    return 0;\n}\n"
    )
    scan = scan_file(src)
    assert {f.name for f in scan.functions} == {
        "SymCryptCallbackAlloc",
        "SymCryptRsaSelftest",
        "SymCryptRsaSignVerifyPct",
    }
    assert not scan.unextracted


def test_symcrypt_call_is_cdecl_in_this_tree() -> None:
    assert KW_TO_CONV["SYMCRYPT_CALL"] == "cdecl"
