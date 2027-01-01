/*
 * cdchange -- the disc in a CD drive is changed while a file on it is open.
 *
 * The host (usbunplug/unplug.py) puts the other disc in when a "[UNPLUG] cycle N disc" line appears.
 * After that the drive shows the new disc's label and file, not the old one's; the file that was
 * open on the old disc doesn't read the new one; and with the first disc back, all is as before.
 */
#include <windows.h>
#include <winioctl.h>

ULONG __cdecl DbgPrint(const char *Format, ...);
#define SAY(...) DbgPrint("[UNPLUG] " __VA_ARGS__)

static int failures;
#define CHECK(cond, ...) do { if (!(cond)) { SAY("FAIL " __VA_ARGS__); failures++; } } while (0)

static BYTE raw[8192];
static WCHAR root[] = L"X:\\";

/* Unbuffered, so that the drive is asked and not the cache. */
static HANDLE open_file(WCHAR which)
{
    WCHAR name[] = L"X:\\?.TXT";
    name[0] = root[0];
    name[3] = which;
    return CreateFileW(name, GENERIC_READ, FILE_SHARE_READ, NULL, OPEN_EXISTING, FILE_FLAG_NO_BUFFERING, NULL);
}

/* The file's first character, or 0 with the error in *err. */
static char first_char(HANDLE h, DWORD *err)
{
    BYTE *buf = (BYTE *)(((ULONG_PTR)raw + 4095) & ~(ULONG_PTR)4095);
    LARGE_INTEGER zero = {{0}};
    DWORD got = 0;

    buf[0] = 0;
    *err = 0;
    if (!SetFilePointerEx(h, zero, NULL, FILE_BEGIN) || !ReadFile(h, buf, 2048, &got, NULL) || !got)
    {
        *err = GetLastError();
        return 0;
    }
    return buf[0];
}

/* The label's last character: the discs are DISC_A and DISC_B. */
static WCHAR label(DWORD *serial, DWORD *err)
{
    WCHAR text[64] = L"";

    *err = GetVolumeInformationW(root, text, 64, serial, NULL, NULL, NULL, 0) ? 0 : GetLastError();
    return *err ? 0 : text[lstrlenW(text) - (text[0] != 0)];
}

static void look(WCHAR now, WCHAR before)
{
    DWORD err, serial;
    HANDLE h = open_file(now);
    char c;

    CHECK(label(&serial, &err) == now, "disc %c: label wrong, error %lu\n", now, err);
    CHECK(h != INVALID_HANDLE_VALUE, "disc %c: its file doesn't open, error %lu\n", now, GetLastError());
    if (h != INVALID_HANDLE_VALUE)
    {
        c = first_char(h, &err);
        CHECK(c == (char)now, "disc %c: its file reads %02x, error %lu\n", now, c, err);
        CloseHandle(h);
    }
    h = open_file(before);
    err = GetLastError();
    CHECK(h == INVALID_HANDLE_VALUE && err == ERROR_FILE_NOT_FOUND, "disc %c: the other disc's file: %p, error %lu\n", now, h, err);
    if (h != INVALID_HANDLE_VALUE)
        CloseHandle(h);
}

static void change(int cycle, WCHAR from, WCHAR to)
{
    HANDLE old = open_file(from);
    DWORD start, err, last = ~0u, serial;
    WCHAR seen;
    char c;

    CHECK(old != INVALID_HANDLE_VALUE && first_char(old, &err) == (char)from, "disc %c: file not readable\n", from);
    SAY("cycle %d disc dev=cdchg drive=disc%c\n", cycle, from == 'A' ? 'b' : 'a');
    start = GetTickCount();
    do
    {
        Sleep(200);
        seen = label(&serial, &err);
        if (err != last)
            SAY("%lu ms: label %c, error %lu\n", GetTickCount() - start, seen ? seen : '-', err);
        last = err;
    } while (seen != to && GetTickCount() - start < 90000);
    CHECK(seen == to, "disc %c didn't appear\n", to);

    look(to, from);
    c = first_char(old, &err);
    SAY("the file open on disc %c: %02x, error %lu\n", from, c, err);
    CHECK(!c && err, "the file open on disc %c read the new disc\n", from);
    CloseHandle(old);
    look(to, from);
}

int main(void)
{
    DWORD err, serial;
    WCHAR c;

    SetErrorMode(SEM_FAILCRITICALERRORS); /* no dialog that asks for the disc */
    for (c = 'A'; c <= 'Z'; c++)
    {
        root[0] = c;
        if (GetDriveTypeW(root) == DRIVE_CDROM && label(&serial, &err) == 'A')
            break;
    }
    if (c > 'Z')
    {
        SAY("FAIL no drive with DISC_A\n");
        failures++;
    }
    else
    {
        look('A', 'B');
        change(1, 'A', 'B');
        change(2, 'B', 'A');
    }
    SAY("done VERDICT=%s\n", failures ? "FAIL" : "PASS");
    return failures;
}
