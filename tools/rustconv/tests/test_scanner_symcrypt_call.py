"""SymCrypt's `SYMCRYPT_CALL` convention macro (rsaenh's implglue.c).

It is `__fastcall` on i386 and empty everywhere else (symcrypt_internal.h:133), FASTCALL's
shape. Unknown to the convention table, tree-sitter-c misparsed
`void SYMCRYPT_CALL SymCryptRsaSelftest( void ) {}` as a declaration plus a parenthesised
declarator, so the function left the translation plan and translate refused the TU; and
the callbacks that DID scan carried no convention, i.e. cdecl, where the vendored SymCrypt
library calls them __fastcall on i386.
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


def test_symcrypt_call_is_fastcall() -> None:
    assert KW_TO_CONV["SYMCRYPT_CALL"] == "fastcall"
