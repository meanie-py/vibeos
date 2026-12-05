/* dbcs932: cdfs and fastfat on a DBCS OEM code page (932), the case 40fa51121f5 fixed but
 * nothing could boot into. The payload's hive_inf sets ACP and OEMCP to 932.
 *   1. GetACP/GetOEMCP are 932 (else the hive override did not take, and nothing below means
 *      anything).
 *   2. fastfat (the temp dir if writable, else the harness's FAT tempdisk C:): create U+8868 ".txt". In Shift-JIS that is 0x95 0x5C, and 0x5C is
 *      '\\', the classic trail byte a single-byte walk misreads as a separator. Then a long
 *      Japanese name, which needs a generated short name: list both back by FindFirstFileW,
 *      take each short name and open the file through it. RtlOemStringToCountedUnicodeSize
 *      used to size a two-byte OEM character as two UTF-16 units, so short names came out
 *      too long.
 *   3. cdfs (the system drive on the live CD): open a nonexistent U+8868 ".txt". The answer
 *      must be ERROR_FILE_NOT_FOUND, not ERROR_INVALID_NAME: CdIsLegalName judged the 0x5C
 *      trail byte alone when FsRtlIsLeadDbcsCharacter was FALSE for every byte.
 * Every line names what it saw, as UTF-16 hex, so a FAIL needs no rerun to read.
 * Verdict: "[DBCS932] done VERDICT=PASS|FAIL". */
#include <windows.h>
#include <stdio.h>

ULONG __cdecl DbgPrint(const char *Format, ...);
#define SAY(...) DbgPrint("[DBCS932] " __VA_ARGS__)

static LONG failures;
#define CHECK(cond, ...) do { if (!(cond)) { SAY("FAIL " __VA_ARGS__); failures++; } } while (0)

static void hex(char *out, size_t n, const WCHAR *s)
{
    size_t o = 0;
    out[0] = 0;
    for (; *s && o + 6 < n; s++)
        o += (size_t)snprintf(out + o, n - o, "%04X ", (unsigned)*s);
}

static void fat_name(const WCHAR *dir, const WCHAR *leaf, const char *label)
{
    WCHAR full[MAX_PATH], shrt[MAX_PATH], via[MAX_PATH];
    char h1[512], h2[512];
    WIN32_FIND_DATAW fd;
    HANDLE f, h;
    DWORD w, n;

    wsprintfW(full, L"%s%s", dir, leaf);
    DeleteFileW(full);
    h = CreateFileW(full, GENERIC_WRITE, 0, NULL, CREATE_NEW, FILE_ATTRIBUTE_NORMAL, NULL);
    CHECK(h != INVALID_HANDLE_VALUE, "%s: create err=%lu\n", label, GetLastError());
    if (h == INVALID_HANDLE_VALUE) return;
    WriteFile(h, "dbcs", 4, &w, NULL);
    CloseHandle(h);

    f = FindFirstFileW(full, &fd);
    CHECK(f != INVALID_HANDLE_VALUE, "%s: find err=%lu\n", label, GetLastError());
    if (f != INVALID_HANDLE_VALUE) {
        FindClose(f);
        hex(h1, sizeof h1, fd.cFileName);
        hex(h2, sizeof h2, fd.cAlternateFileName);
        SAY("%s: listed long=[%s] short=[%s]\n", label, h1, h2);
        CHECK(lstrcmpW(fd.cFileName, leaf) == 0, "%s: listed name differs from the created one\n", label);
    }

    n = GetShortPathNameW(full, shrt, MAX_PATH);
    CHECK(n > 0 && n < MAX_PATH, "%s: GetShortPathNameW err=%lu\n", label, GetLastError());
    if (n > 0 && n < MAX_PATH) {
        const WCHAR *base = wcsrchr(shrt, L'\\');
        char oem[64];
        int ob;
        base = base ? base + 1 : shrt;
        /* An 8.3 name is at most 12 OEM bytes; a DBCS character is two of them. */
        ob = WideCharToMultiByte(CP_OEMCP, 0, base, -1, oem, sizeof oem, NULL, NULL) - 1;
        hex(h1, sizeof h1, base);
        SAY("%s: short=[%s] oem_bytes=%d\n", label, h1, ob);
        CHECK(ob > 0 && ob <= 12, "%s: short name is %d OEM bytes, more than 8.3 allows\n", label, ob);
        lstrcpyW(via, shrt);
        h = CreateFileW(via, GENERIC_READ, FILE_SHARE_READ, NULL, OPEN_EXISTING, 0, NULL);
        CHECK(h != INVALID_HANDLE_VALUE, "%s: open via short name err=%lu\n", label, GetLastError());
        if (h != INVALID_HANDLE_VALUE) CloseHandle(h);
    }
    DeleteFileW(full);
}

static void fs_of(const WCHAR *path, const char *label)
{
    WCHAR root[4] = { path[0], L':', L'\\', 0 }, fs[32] = L"?";
    char a[32];
    GetVolumeInformationW(root, NULL, 0, NULL, NULL, NULL, fs, 32);
    WideCharToMultiByte(CP_ACP, 0, fs, -1, a, sizeof a, NULL, NULL);
    SAY("%s is on %c: (%s)\n", label, (char)path[0], a);
}

int main(void)
{
    WCHAR tmp[MAX_PATH], sys[MAX_PATH], cd[MAX_PATH];
    HANDLE h;
    DWORD e;

    SAY("start ACP=%u OEMCP=%u\n", GetACP(), GetOEMCP());
    CHECK(GetACP() == 932 && GetOEMCP() == 932, "code pages are not 932: the payload hive did not apply\n");

    GetTempPathW(MAX_PATH, tmp);
    {
        /* As fatprobe: the amd64 livecd's %TEMP% is on the CD; the harness's FAT tempdisk is C:. */
        WCHAR probe[MAX_PATH];
        HANDLE w;
        wsprintfW(probe, L"%sdbcs932-writable.tmp", tmp);
        w = CreateFileW(probe, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, FILE_FLAG_DELETE_ON_CLOSE, NULL);
        if (w == INVALID_HANDLE_VALUE)
            lstrcpyW(tmp, L"C:\\");
        else
            CloseHandle(w);
    }
    fs_of(tmp, "fat dir");
    {
        WCHAR root[4] = { tmp[0], L':', L'\\', 0 }, fs[32] = L"";
        GetVolumeInformationW(root, NULL, 0, NULL, NULL, NULL, fs, 32);
        CHECK(fs[0] == L'F' && fs[1] == L'A' && fs[2] == L'T',
              "no FAT volume to write on, so the fastfat checks below test nothing\n");
    }
    fat_name(tmp, L"\x8868.txt", "fat 0x5C trail");
    fat_name(tmp, L"\x30C6\x30B9\x30C8\x306E\x9577\x3044\x540D\x524D.txt", "fat long DBCS");

    GetSystemDirectoryW(sys, MAX_PATH);
    fs_of(sys, "system");
    wsprintfW(cd, L"%c:\\\x8868.txt", sys[0]);
    h = CreateFileW(cd, GENERIC_READ, FILE_SHARE_READ, NULL, OPEN_EXISTING, 0, NULL);
    e = GetLastError();
    if (h != INVALID_HANDLE_VALUE) CloseHandle(h);
    SAY("cd 0x5C trail: open err=%lu\n", e);
    CHECK(h == INVALID_HANDLE_VALUE && e == ERROR_FILE_NOT_FOUND,
          "cd 0x5C trail: expected ERROR_FILE_NOT_FOUND (2), got %lu\n", e);

    SAY("done VERDICT=%s failures=%ld\n", failures ? "FAIL" : "PASS", failures);
    return failures ? 1 : 0;
}
