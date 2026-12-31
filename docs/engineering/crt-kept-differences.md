# Where our C runtime differs from Windows 11 on purpose

Each row was compared with Windows 11 directly. A difference that isn't here is a bug. When one is
fixed, take its row out and lower the count that allowed it: `tools/payloads/crtvalue/known.inc`
for values, `ratchet-amd64.txt` in `crtwinetest` (64-bit) and `wow64winetest` (32-bit) for Wine's
tests.

## Failing lines in Wine's msvcrt tests

The same five lines fail in 64-bit and in 32-bit programs. ucrtbase has none.

| Line | What differs | Why it stays |
|---|---|---|
| `string.c:4955`, `string.c:4958` | | They fail on Windows 11 too. |
| `cpp.c:1112` | The undecorated form of a C++ name that is cut off | Windows prints leftovers (` ?? ::Bla`). |
| `file.c:1590` | `_read` into a buffer too small for one converted character returns -1 on Windows | A quirk of the native DLL. |
| `heap.c:528` | `_get_heap_handle` returns the process heap | msvcrt shares it, as in ReactOS. |

`heap.c:443`, `:447` and `:451` (the small-block heap's threshold) fail in 32-bit programs on
Windows 11 and pass here.

## Checks Windows 11 doesn't run

A few more checks run here than on Windows 11 and pass: in `cpp` 3 (one is a cast that newer Windows
refuses, `cpp.c:1002`; the other 2 are not explained yet) and in `locale` 1 (not explained yet).

## Behaviour

| Function | Here | Windows 11 | Why |
|---|---|---|---|
| `pow` and the `_matherr` handler | The handler is called everywhere | Called in 32-bit programs, not in 64-bit ones | It is documented, and Wine's test expects it. |
| `fma` and `fmaf` of an invalid operation (`inf * 0`, `inf - inf`) | errno is EDOM | errno isn't set | C allows both, and Wine's test expects EDOM. |
| `sin`, `cos`, `tan` near multiples of pi | The correct result | Off in the last digits | x87 reduces the argument with a 66-bit pi. Look again if a program depends on it. |
| `$I10_OUTPUT` | Rounds an exact half up | Goes either way | Its scaling error decides, in a way not worked out. Of 10,980 recorded values 29 differ: 27 exact halves, one within 1/1000 of a half in the 21st digit, and 1e22 with no digits asked for. In 533 more only a leftover digit after the NUL differs (`tests/i10_output.rs` in `msvcrt-difftest`). |

## Character types and case

`crtvalue` counts these in blocks of 256 characters, not in characters.

| Function | What differs | Why |
|---|---|---|
| `GetStringTypeW`, and the `isw*` functions that use it | 1,841 characters that Windows 11 reports as undefined (type 0) have a type here | Our table covers more of Unicode. Don't remove them to match Windows. (CT_CTYPE1, our table compared with Windows' on the host, 2026-12-22.) |
| The same | 85 Cherokee letters, U+13A0 to U+13F4, are uppercase here | Unicode made them uppercase when it added the lowercase ones. |
| ntdll's `towupper` | More characters have an uppercase form, in 13 blocks: 01, 02, 03, 05, 10, 13, 1c, 1d, 2c, 2d, a6, a7, ab | They are newer than Windows' table. |
