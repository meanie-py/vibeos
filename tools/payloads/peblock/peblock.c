/* Does a path call give the PEB lock back? The main thread converts paths, then a second thread has to get
 * the lock within 5 s. Relative paths matter: they compare the result with the current directory. */
#include <windows.h>
#include <stdio.h>
#ifdef ON_WINDOWS
#define SAY printf
#else
ULONG __cdecl DbgPrint(const char *f, ...);
#define SAY DbgPrint
#endif
VOID NTAPI RtlAcquirePebLock(VOID); VOID NTAPI RtlReleasePebLock(VOID);
#define BITS (int)(sizeof(void *) * 8)
static DWORD WINAPI other(void *p) { RtlAcquirePebLock(); RtlReleasePebLock(); return 0; }
static int held(void)
{
    HANDLE t = CreateThread(NULL, 0, other, NULL, 0, NULL); int r = WaitForSingleObject(t, 5000) != WAIT_OBJECT_0;
    CloseHandle(t); return r;
}
int main(int argc, char **argv)
{
    static const WCHAR *paths[] = { L".\\", L".", L"*", L".\\*", L"none.txt", L"sub\\none.txt", L"..", L"", L"C:none.txt", L"\\none" };
    WCHAR cwd[MAX_PATH]; WIN32_FIND_DATAW fd; int i, n, bad = 0; HANDLE h;
    GetWindowsDirectoryW(cwd, MAX_PATH);
    if (!SetCurrentDirectoryW(cwd)) return 2;
    SAY("[PEBLOCK] %d-bit start, lock %s\n", BITS, held() ? "HELD" : "free");
    for (i = 0; i < (int)(sizeof paths / sizeof *paths); i++)
    {
        h = FindFirstFileW(paths[i], &fd); if (h != INVALID_HANDLE_VALUE) FindClose(h);
        GetFileAttributesW(paths[i]);
        h = CreateFileW(paths[i], GENERIC_READ, 7, NULL, OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS, NULL); if (h != INVALID_HANDLE_VALUE) CloseHandle(h);
        if (!held()) { SAY("[PEBLOCK] %d-bit \"%ls\": ok\n", BITS, paths[i]); continue; }
        for (n = 0; n < 100 && held(); n++) RtlReleasePebLock(); /* so that the next path starts clean */
        bad++; SAY("[PEBLOCK] %d-bit \"%ls\": lock HELD, %d times\n", BITS, paths[i], n);
    }
    SAY("[PEBLOCK] %d-bit %s\n", BITS, bad ? "FAIL" : "ok");
    if (argc > 1) return bad;
    {   /* the 64-bit program starts the 32-bit one, which lies in \peblock */
        STARTUPINFOW si = { sizeof si }; PROCESS_INFORMATION pi; DWORD code = 99; WCHAR line[MAX_PATH];
        wsprintfW(line, L"%.2s\\peblock\\peblock32.exe x", cwd);
        if (CreateProcessW(NULL, line, NULL, NULL, TRUE, 0, NULL, NULL, &si, &pi)) { WaitForSingleObject(pi.hProcess, 300000); GetExitCodeProcess(pi.hProcess, &code); }
        bad += code != 0; SAY("[PEBLOCK] %s (32-bit: %lu)\n[PEBLOCK] done\n", bad ? "FAIL" : "PASS", code);
    }
    return bad;
}
