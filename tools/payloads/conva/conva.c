/* conva — conutils' six `...` entry points (ConPrintf, ConResPrintf, ConResPrintfEx,
 * ConMsgPrintf, ConResMsgPrintf, ConResMsgPrintfEx) must hand their arguments to the
 * va_list cores exactly as a C compiler's va_start would. Since 2026-12-20 they are
 * per-arch asm trampolines in conutils-rust (src/conutils/variadic.rs), not C, and a
 * wrong va_list ABI is the bug a smoke cannot see: output simply comes out wrong.
 *
 * Linked against the build's own libconutils.a + libconutils_rust.a. Every call writes
 * through a capturing CON_STREAM; the expected text is computed from the SAME format and
 * arguments by an ordinary C variadic function calling the same _vsnwprintf / FormatMessageW
 * the cores use. Arguments span every path: register and stack varargs (9+ variadics), a
 * double (arm64 passes variadic floats in x-registers; amd64 in both), %I64x, %s/%ls/%c,
 * and FormatMessage %1..%n inserts including a %3!I64x! (8 bytes in a va_list on every arch;
 * on 32-bit that is two slots, which kernel32 read as one until 2026-12-20, shifting every later
 * insert). Since the expected text comes from that same FormatMessage, one more check compares
 * a direct FormatMessageW call with a literal. with FORMAT_MESSAGE_ARGUMENT_ARRAY set by the caller
 * (the entry points must clear it). Every trampoline shape is hit: 2, 3, 4, 5 fixed args.
 *
 * Verdict: "[CONVA] done VERDICT=PASS|FAIL". */
#define UNICODE
#define _UNICODE
#include <windows.h>
#include <stdarg.h>
#include <wchar.h>
#include "conva.h"

ULONG __cdecl DbgPrint(const char *Format, ...);

/* conutils' API (sdk/lib/conutils/stream.h, outstream.h); CON_STREAM is opaque. */
typedef struct _CON_STREAM CON_STREAM, *PCON_STREAM;
typedef enum { Binary = 0, AnsiText, WideText, UTF16Text, UTF8Text } CON_STREAM_MODE;
typedef INT (__stdcall *CON_WRITE_FUNC)(PCON_STREAM, PCWSTR, DWORD);
BOOL ConStreamInitEx(PCON_STREAM, PVOID, CON_STREAM_MODE, UINT, CON_WRITE_FUNC);
INT __cdecl ConPrintf(PCON_STREAM, PCWSTR, ...);
INT __cdecl ConResPrintf(PCON_STREAM, UINT, ...);
INT __cdecl ConResPrintfEx(PCON_STREAM, HINSTANCE, UINT, LANGID, ...);
INT __cdecl ConMsgPrintf(PCON_STREAM, DWORD, LPCVOID, DWORD, DWORD, ...);
INT __cdecl ConResMsgPrintf(PCON_STREAM, DWORD, UINT, ...);
INT __cdecl ConResMsgPrintfEx(PCON_STREAM, HINSTANCE, DWORD, UINT, LANGID, ...);

static void SAY(const char *Format, ...)
{
    char line[1024];
    va_list args;
    DWORD n;
    HANDLE out = GetStdHandle(STD_OUTPUT_HANDLE);
    int len = lstrlenA(lstrcpyA(line, "[CONVA] "));
    va_start(args, Format);
    wvsprintfA(line + len, Format, args);
    va_end(args);
    DbgPrint("%s\n", line);
    if (out && out != INVALID_HANDLE_VALUE)
        WriteFile(out, line, lstrlenA(line), &n, NULL);
}

/* ---- the capturing stream ------------------------------------------------------------- */
static unsigned char stream_storage[512] __attribute__((aligned(16))); /* sizeof(CON_STREAM) < 128 */
#define S ((PCON_STREAM)stream_storage)
static WCHAR got[2048];
static DWORD got_len;

static INT __stdcall capture(PCON_STREAM Stream, PCWSTR text, DWORD len)
{
    (void)Stream;
    if (got_len + len >= ARRAYSIZE(got))
        len = ARRAYSIZE(got) - 1 - got_len;
    CopyMemory(got + got_len, text, len * sizeof(WCHAR));
    got_len += len;
    got[got_len] = 0;
    return (INT)len;
}

/* ---- the expected text, from an ordinary C va_start ----------------------------------- */
static WCHAR want[2048];

static void expect_printf(PCWSTR fmt, ...)
{
    va_list args;
    va_start(args, fmt);
    _vsnwprintf(want, ARRAYSIZE(want) - 1, fmt, args);
    want[ARRAYSIZE(want) - 1] = 0;
    va_end(args);
}

static void expect_msg(PCWSTR fmt, ...)
{
    va_list args;
    PWSTR buf = NULL;
    va_start(args, fmt);
    want[0] = 0;
    if (FormatMessageW(FORMAT_MESSAGE_FROM_STRING | FORMAT_MESSAGE_ALLOCATE_BUFFER, fmt, 0, 0,
                       (PWSTR)&buf, 0, &args) && buf)
    {
        lstrcpynW(want, buf, ARRAYSIZE(want));
        LocalFree(buf);
    }
    va_end(args);
}

static int failures, checks;

static void verdict(const char *what, int ret)
{
    checks++;
    if (lstrcmpW(got, want) != 0 || want[0] == 0)
    {
        failures++;
        SAY("FAIL %s (ret %d)\n  got:  %ls\n  want: %ls\n", what, ret, got, want);
    }
    else
        SAY("ok   %s: %ls\n", what, got);
    got_len = 0;
    got[0] = 0;
}

static WCHAR res[512];
static PCWSTR load(UINT id)
{
    res[0] = 0;
    LoadStringW(GetModuleHandleW(NULL), id, res, ARRAYSIZE(res));
    return res;
}

#define PF_FMT L"%d|%s|%ls|%I64x|%c|%u|%x|%.2f|%d|%s"
#define PF_ARGS -42, L"wide", L"also wide", big, L'Z', 4000000000u, 0xBEEFu, pi, 7, L"tail"

int main(void)
{
    HINSTANCE hInst = GetModuleHandleW(NULL);
    const ULONGLONG big = 0x0123456789ABCDEFull;
    const double pi = 3.25;
    int r;

    SAY("start (sizeof(void*)=%d)\n", (int)sizeof(void *));
    /* ConStreamInitEx refuses a NULL handle and then leaves the stream's lock uninitialized
     * (a zeroed critical section: the first ConPrintf waits forever), so hand it a real,
     * non-console handle. The capturing WriteFunc never touches it. */
    if (!ConStreamInitEx(S, CreateEventW(NULL, TRUE, FALSE, NULL), UTF16Text, (UINT)-1, capture))
    {
        SAY("done VERDICT=FAIL (ConStreamInitEx refused the stream)\n");
        return 1;
    }

    /* ConPrintf: 2 fixed, 10 variadic (past x2-x7 / r8-r9 into the stack). */
    r = ConPrintf(S, PF_FMT, PF_ARGS);
    expect_printf(PF_FMT, PF_ARGS);
    verdict("ConPrintf 10 args", r);

    /* ConResPrintf: 2 fixed. ConResPrintfEx: 4 fixed (va_list as the 5th arg). */
    r = ConResPrintf(S, IDS_PRINTF, PF_ARGS);
    expect_printf(load(IDS_PRINTF), PF_ARGS);
    verdict("ConResPrintf 10 args", r);
    r = ConResPrintfEx(S, hInst, IDS_PRINTF, MAKELANGID(LANG_NEUTRAL, SUBLANG_NEUTRAL), PF_ARGS);
    expect_printf(load(IDS_PRINTF), PF_ARGS);
    verdict("ConResPrintfEx 10 args", r);

    /* ConMsgPrintf: 5 fixed (every variadic on the stack on amd64). The caller sets
     * FORMAT_MESSAGE_ARGUMENT_ARRAY, which the entry point must clear: these are a va_list. */
#define MSG_FMT L"%1!d! %2 %3!I64x! %4!c! %5!u! %6 %7!d! %8 %9!x!"
#define MSG_ARGS -9, L"two", big, L'Q', 4000000000u, L"six", 77, L"eight", 0xCAFEu
    r = ConMsgPrintf(S, FORMAT_MESSAGE_FROM_STRING | FORMAT_MESSAGE_ARGUMENT_ARRAY, MSG_FMT, 0, 0, MSG_ARGS);
    expect_msg(MSG_FMT, MSG_ARGS);
    verdict("ConMsgPrintf 9 inserts", r);

    /* ConResMsgPrintf: 3 fixed. ConResMsgPrintfEx: 5 fixed. */
    r = ConResMsgPrintf(S, FORMAT_MESSAGE_ARGUMENT_ARRAY, IDS_MSG, MSG_ARGS);
    expect_msg(load(IDS_MSG), MSG_ARGS);
    verdict("ConResMsgPrintf 9 inserts", r);
    r = ConResMsgPrintfEx(S, hInst, FORMAT_MESSAGE_ARGUMENT_ARRAY, IDS_MSG,
                          MAKELANGID(LANG_NEUTRAL, SUBLANG_NEUTRAL), MSG_ARGS);
    expect_msg(load(IDS_MSG), MSG_ARGS);
    verdict("ConResMsgPrintfEx 9 inserts", r);

    /* The literal: FormatMessage itself, not only the entry points, must read %3!I64x! whole. */
    expect_msg(MSG_FMT, MSG_ARGS);
    lstrcpyW(got, want);
    lstrcpyW(want, L"-9 two 123456789abcdef Q 4000000000 six 77 eight cafe");
    verdict("FormatMessageW I64 insert vs literal", 0);

    SAY("done VERDICT=%s (%d/%d)\n", failures ? "FAIL" : "PASS", checks - failures, checks);
    return failures;
}
