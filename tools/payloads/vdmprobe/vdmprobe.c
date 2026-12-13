/* vdmprobe — what happens when a process asks to run DOS or 16-bit Windows code?
 *
 * The x64-primary plan has to say what retiring the i386 kernel loses for 16-bit and DOS
 * programs, which ran on 32-bit Windows through NTVDM and never ran on 64-bit Windows. This
 * measures it rather than predicting it. Each case writes a tiny program to disk, starts it
 * with CreateProcessW and reports what came back: the error, or the exit code it ran to.
 *   dos.com    a DOS .COM:  mov ax,4C07h / int 21h  (exits 7 if anything ran it)
 *   dosmz.exe  an MZ-only DOS .EXE with the same code
 *   ne16.exe   an MZ stub whose e_lfanew names an NE (16-bit Windows) header
 *   ctl.bat    control, a batch file:  exit 7, through cmd.exe
 * The 64-bit build runs the cases, then starts the 32-bit build (bin\vdmprobe32.exe, which
 * runs under WoW64 on amd64) and waits for it, so both bitnesses report from one boot.
 * Verdict line: "[VDMPROBE] done". Nothing here passes or fails; it records. */
#define _WIN32_WINNT 0x0601
#include <windows.h>

ULONG __cdecl DbgPrint(const char *Format, ...);

#ifdef _WIN64
#define TAG "[VDMPROBE] "
#define DIR L"C:\\vdmprobe64"
#else
#define TAG "[VDMPROBE32] "
#define DIR L"C:\\vdmprobe32"
#endif

static void SAY(const char *Format, ...)
{
    char line[512];
    va_list args;
    DWORD n;
    HANDLE out = GetStdHandle(STD_OUTPUT_HANDLE);
    int len = lstrlenA(lstrcpyA(line, TAG));
    va_start(args, Format);
    wvsprintfA(line + len, Format, args);
    va_end(args);
    DbgPrint("%s", line);
    if (out && out != INVALID_HANDLE_VALUE)
        WriteFile(out, line, lstrlenA(line), &n, NULL);
}

static BOOL put(const WCHAR *path, const void *bytes, DWORD size)
{
    DWORD n;
    HANDLE h = CreateFileW(path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
    BOOL ok;
    if (h == INVALID_HANDLE_VALUE)
        return FALSE;
    ok = WriteFile(h, bytes, size, &n, NULL) && n == size;
    CloseHandle(h);
    return ok;
}

/* mov ax,4C07h ; int 21h */
static const BYTE code[] = { 0xB8, 0x07, 0x4C, 0xCD, 0x21 };

static void run(const char *name, const WCHAR *cmdline)
{
    STARTUPINFOW si = { sizeof si };
    PROCESS_INFORMATION pi;
    WCHAR buf[MAX_PATH * 2];
    DWORD code, wait;
    lstrcpyW(buf, cmdline);
    SetLastError(0);
    if (!CreateProcessW(NULL, buf, NULL, NULL, FALSE, CREATE_NO_WINDOW, NULL, DIR, &si, &pi))
    {
        SAY("%s: CreateProcess FAILED error=%lu\n", name, GetLastError());
        return;
    }
    wait = WaitForSingleObject(pi.hProcess, 30000);
    if (wait != WAIT_OBJECT_0)
    {
        SAY("%s: started (pid %lu) but did not exit in 30s; terminating\n", name, pi.dwProcessId);
        TerminateProcess(pi.hProcess, 0xDEAD);
    }
    else
    {
        GetExitCodeProcess(pi.hProcess, &code);
        SAY("%s: ran, exit=%lu%s\n", name, code, code == 7 ? " (the program ran)" : "");
    }
    CloseHandle(pi.hThread);
    CloseHandle(pi.hProcess);
}

int main(void)
{
    BYTE mz[0x40], ne[0x100];
    WCHAR path[MAX_PATH];
    IMAGE_DOS_HEADER *dos;

    CreateDirectoryW(DIR, NULL);
    SAY("start (%s-bit, ntvdm.exe %s)\n", sizeof(void *) == 8 ? "64" : "32",
        GetFileAttributesW(L"C:\\ReactOS\\system32\\ntvdm.exe") != INVALID_FILE_ATTRIBUTES
            ? "present" : "absent");

    put(DIR L"\\dos.com", code, sizeof code);

    /* MZ-only DOS exe: a 2-paragraph header, the code right after it. */
    ZeroMemory(mz, sizeof mz);
    dos = (IMAGE_DOS_HEADER *)mz;
    dos->e_magic = IMAGE_DOS_SIGNATURE;
    dos->e_cblp = 0x20 + sizeof code;
    dos->e_cp = 1;
    dos->e_cparhdr = 2;
    dos->e_maxalloc = 0xFFFF;
    dos->e_sp = 0x100;
    CopyMemory(mz + 0x20, code, sizeof code);
    put(DIR L"\\dosmz.exe", mz, 0x20 + sizeof code);

    /* NE: the same stub, e_lfanew at 0x80 naming an "NE" header (16-bit Windows). */
    ZeroMemory(ne, sizeof ne);
    CopyMemory(ne, mz, 0x20 + sizeof code);
    dos = (IMAGE_DOS_HEADER *)ne;
    dos->e_cblp = 0;
    dos->e_cp = 2;
    dos->e_lfarlc = 0x40;
    dos->e_lfanew = 0x80;
    ne[0x80] = 'N';
    ne[0x81] = 'E';
    put(DIR L"\\ne16.exe", ne, sizeof ne);

    put(DIR L"\\ctl.bat", "@exit 7\r\n", 9);

    run("dos.com", DIR L"\\dos.com");
    run("dosmz.exe", DIR L"\\dosmz.exe");
    run("ne16.exe", DIR L"\\ne16.exe");
    run("ctl.bat (control)", DIR L"\\ctl.bat");

#ifdef _WIN64
    ExpandEnvironmentStringsW(L"%SystemRoot%\\bin\\vdmprobe32.exe", path, MAX_PATH);
    if (GetFileAttributesW(path) == INVALID_FILE_ATTRIBUTES)
        SAY("vdmprobe32.exe not staged at %ls\n", path);
    else
        run("vdmprobe32.exe (the same cases under WoW64)", path);
#else
    (void)path;
#endif
    SAY("done\n");
    return 0;
}
