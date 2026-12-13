/*
 * spawn32.exe — the i386 process-creation guest. Built with the llvm-mingw
 * i686 target, no CRT (plain _start entry, same as Hello32.c/Reg32.c),
 * importing kernel32 only, loaded through the genuine 32-bit loader.
 *
 * What it proves: a 32-bit guest can START ANOTHER 32-BIT PROCESS. The lane
 * doc ranks this the #1 real gap ("every installer and every app that shells
 * out hits this") and says its status is genuinely UNKNOWN rather than
 * known-broken, so measuring it on today's tree is the first move. This guest
 * is that measurement, and it is expected to FAIL when first landed. That is
 * the point: a red rung with a GetLastError beside it is a diagnosis, and it
 * is the thing no host-side test can produce, because the whole question is
 * what the 32-bit syscall thunks do with a handle to a DIFFERENT process.
 *
 * Traced prediction, recorded here so the boot can refute it. ReactOS builds a
 * child in two steps -- NtCreateProcessEx, then NtCreateThread for the initial
 * thread, passing the CHILD's ProcessHandle (kernel32-rust proc_create.rs, at
 * the "Create the Kernel Thread Object" call). wow64_manual.c's NtCreateThread
 * thunk refuses any ProcessHandle that is not -1, deliberately and with a
 * reason -- a cross-process thread has no per-thread entry in the target and
 * nobody would initialize it. So rung 1 should fail with the child's main
 * thread never created, and CreateProcess should report the failure its own
 * source comments as "a process is not allowed to exist without a main
 * thread". If rung 1 PASSES, that prediction was wrong and the interesting
 * question moves to rungs 2-5.
 *
 * Self-spawning on purpose: staging is all-or-nothing (`_wow64_guest_ok`), so
 * a guest that needed a second binary on the media would be one more way for
 * the whole ladder to go unstaged. The child is this same .exe with one extra
 * argument, which also makes "the child is a 32-bit process" trivially true by
 * construction -- so rung 2 tests the SYSTEM's view of it, not the file's.
 *
 * The rungs, and what each one would catch:
 *   1  CreateProcessW(CREATE_SUSPENDED) succeeds     (the initial thread exists at all)
 *   2  IsWow64Process(child) is TRUE                 (the child came up as a guest, not native)
 *   3  ResumeThread releases it                      (cross-process suspend count is real)
 *   4  the child reaches its own exit                (it ran, rather than dying on entry)
 *   5  its exit code arrives intact                  (the parent can actually collect a result)
 *   6  CreateRemoteThread into the RUNNING child      (the other half of task #64)
 *   7  that injected thread runs to completion        (it was initialised, not just created)
 *   9  (x86-64 only) a 32-bit child runs to its exit code   (syswow64\hello32)
 *  15  %windir%\system32\cmd.exe /c exit 7 returns 7         (a system program, by
 *      its system32 path: from the 32-bit build WoW64 redirects that to syswow64, so
 *      it fails with "file not found" unless cmd.exe has an i386 twin there. vdmprobe
 *      found exactly that gap 2026-12-12; every `.bat` and system() call goes this way)
 *  16  a DOS .COM, an MZ-only DOS exe and a 16-bit Windows NE exe (written beside this
 *      exe) each fail to start
 *      with ERROR_BAD_EXE_FORMAT, as on x64 Windows: no NTVDM is carried (decision
 *      2026-12-12). Before, the VDM path failed them with 2 (native) or 87 (WoW64).
 *
 * Rung 3 is worth its own code because it is a SECOND cross-process operation
 * on a different syscall (NtResumeThread, not NtCreateThread): if rung 1 is
 * ever fixed and rung 3 then fails, the two refusals were independent and the
 * fix was partial.
 *
 * Verdict contract (same as the other ladder guests): exit code 0x600D on PASS;
 * distinct 0xBAEx codes name the failing rung so serial alone triages. The
 * child half exits 0x0C41, which is neither PASS nor a 0xBAEx, so a child
 * verdict can never be mistaken for the parent's.
 */

#include <windows.h>

#define S32_FAIL_MODPATH   0xBAE0 /* could not learn our own path -- fixture fault, not a verdict */
#define S32_FAIL_CREATE    0xBAE1 /* CreateProcessW failed -- the predicted failure */
#define S32_FAIL_NOT_WOW64 0xBAE2 /* child is not a 32-bit process under WoW64 */
#define S32_FAIL_RESUME    0xBAE3 /* ResumeThread failed -- cross-process suspend broken */
#define S32_FAIL_WAIT      0xBAE4 /* child never terminated */
#define S32_FAIL_EXITCODE  0xBAE5 /* child ran but its exit code did not survive */
#define S32_FAIL_READY     0xBAE6 /* child never reached its own code */
#define S32_FAIL_REMOTE    0xBAE7 /* CreateRemoteThread failed */
#define S32_FAIL_REMOTE_RUN 0xBAE8 /* remote thread created but never ran its body */
#define S64_FAIL_GUEST32   0xBAEA /* x86-64 only: a 32-bit child did not run to its exit code */
#define S64_FAIL_REMOTE32  0xBAEB /* x86-64 only: CreateRemoteThread into a RUNNING 32-bit child */
#define S64_FAIL_REMOTENAT 0xBAEC /* x86-64 only: CreateRemoteThread into a RUNNING native process */
#define S64_FAIL_BAGGAGE   0xBAED /* x86-64 only: a native kernel32/msvcrt is mapped in this process */
#define S64_FAIL_NATIVE    0xBAEE /* x86-64 only: native child xinject (threads INTO this process) failed */
#define S64_FAIL_KILL      0xBAEF /* x86-64 only: TerminateProcess did not end a spinning guest child */
#define S32_FAIL_CMD       0xBAE9 /* rung 15: system32\cmd.exe /c exit 7 did not return 7 */
#define S32_FAIL_16BIT     0xBAD6 /* rung 16: a DOS/16-bit image did not fail with ERROR_BAD_EXE_FORMAT */
#define S32_CHILD_MAGIC    0x0C41 /* child saw the remote thread's signal */
#define S32_CHILD_NOSIGNAL 0x0C42 /* child ran but nothing ever signalled it */
#define S32_REMOTE_MAGIC   0x0DEF /* what the injected thread returns */
#define S32_PASS           0x600D

/* Named so the two halves can find each other without inheriting handles --
 * the point is to test the SYSTEM's cross-process machinery, not handle
 * inheritance. READY is set by the child once it is fully loaded and running
 * its own code; GO is set by the thread the parent injects INTO the child. */
#define S32_EVENT_READY  L"VibeOSSpawn32ChildReady"
#define S32_EVENT_GO     L"VibeOSSpawn32RemoteRan"
/* Why a THIRD event. A thread's exit code only exists while its process does:
 * the child used to exit the moment the injected thread signalled it, and
 * ExitProcess overwrote that thread's 0x0DEF with the process code before the
 * parent could read it -- rung 7 reported the CHILD's verdict back to itself.
 * So the child holds still until the parent has collected rung 7. */
#define S32_EVENT_DONE   L"VibeOSSpawn32ParentDone"
/* Where a child publishes RemoteBody's address, for a parent that is NOT the
 * same image and so cannot take it itself: an x86-64 spawn64 injecting into
 * the 32-bit spawn32 (rung 10). A section, because a named object is the one
 * thing both widths reach the same way. */
#define S32_BODY_MAP     L"VibeOSSpawn32RemoteBody"

/* How long to give a child that should exit immediately. Long enough that a
 * loaded host is not the reason, short enough that a hung child cannot eat the
 * ladder's drain budget -- one stalled guest has cost four later guests their
 * verdicts before now. */
#define CHILD_WAIT_MS 30000

#define CHILD_ARG L" child"

/* Rung 14's child: spin in guest code until killed, after saying so. */
#define SPIN_ARG L" spin"
#define S32_EVENT_SPIN L"VibeOSSpawn32Spinning"
#define S64_KILLED 0x7E57 /* the exit code the parent kills it with */

static void Say(const char *msg)
{
    /* OutputDebugStringA reaches serial via the guest DbgPrint forwarding
     * (int 2d DebugService -> [GUEST32] in the wow64 VEH). */
    OutputDebugStringA(msg);
}

static void SayHex(const char *label, DWORD v)
{
    static const char Digits[] = "0123456789abcdef";
    char buf[96];
    int i = 0, n;
    while (label[i] && i < 72) { buf[i] = label[i]; i++; }
    buf[i++] = ' '; buf[i++] = '0'; buf[i++] = 'x';
    for (n = 28; n >= 0; n -= 4)
        buf[i++] = Digits[(v >> n) & 0xf];
    buf[i++] = '\n';
    buf[i] = 0;
    Say(buf);
}

/* Does the command line carry our marker? Searched as a substring rather than
 * parsed as argv: there is no CRT here to split it, and the marker is one we
 * chose that nothing else on the media uses. */
static BOOL HasMarker(const WCHAR *needle)
{
    const WCHAR *p = GetCommandLineW();
    int i;

    if (!p)
        return FALSE;
    for (; *p; p++) {
        for (i = 0; needle[i] && p[i] == needle[i]; i++)
            ;
        if (!needle[i])
            return TRUE;
    }
    return FALSE;
}

/* A SECOND, independent child signal, and the reason is a hazard rather than
 * tidiness: this guest self-spawns, so if the child fails to recognise itself
 * it runs the PARENT path and spawns its own child, and that is a fork bomb
 * inside the guest. The first signal is the command line -- which is precisely
 * one of the things a WoW64 bug could mangle, and mangling it is the exact
 * condition that triggers the bomb. A guest whose safety guard fails in the
 * same failure it exists to measure is not guarded.
 *
 * So: a named mutex, which does not travel through argument marshalling at
 * all. Whoever creates it first is the parent; anyone who finds it already
 * there is a child. Recursion is capped at one level even if the command line
 * is destroyed entirely, and the two signals are OR'd so a fork bomb now needs
 * BOTH mechanisms to fail at once. The handle is deliberately leaked for the
 * process lifetime -- releasing it would let a grandchild claim the role. */
static HANDLE g_Guard;

static BOOL AnotherInstanceIsParent(void)
{
    g_Guard = CreateMutexW(NULL, FALSE, L"VibeOSSpawn32GuestGuard");
    if (!g_Guard)
        return FALSE; /* no verdict from this signal -- the marker still stands */
    return GetLastError() == ERROR_ALREADY_EXISTS;
}

static BOOL IsChildInvocation(void)
{
    /* Both are consulted, and AnotherInstanceIsParent() must run either way so
     * the parent actually CLAIMS the guard before it spawns anything. */
    BOOL guardSaysChild = AnotherInstanceIsParent();
    return HasMarker(CHILD_ARG) || guardSaysChild;
}

/* "<our full path>" + CHILD_ARG, quoted because the path contains spaces
 * nowhere today and will the first time someone stages from Program Files. */
static BOOL BuildChildCmdline(WCHAR *buf, DWORD cch)
{
    DWORD n;
    int i = 0;

    /* Leave room for the two quotes, CHILD_ARG and the NUL. */
    if (cch < 32)
        return FALSE;
    buf[i++] = L'"';
    n = GetModuleFileNameW(NULL, buf + i, cch - 24);
    /* Truncation returns the buffer size on this path rather than failing, so
     * a full buffer is indistinguishable from a fit -- treat it as failure. */
    if (n == 0 || n >= cch - 24)
        return FALSE;
    i += (int)n;
    buf[i++] = L'"';
    for (n = 0; CHILD_ARG[n]; n++)
        buf[i++] = CHILD_ARG[n];
    buf[i] = 0;
    return TRUE;
}

/* The body the PARENT injects into the CHILD with CreateRemoteThread.
 *
 * Its address is taken in the parent and executed in the child, which is only
 * sound because the child is this very same .exe mapped at the same base -- the
 * self-spawn that rung 2 already relies on. Everything it calls goes through
 * spawn32's own IAT, which the child's loader resolved at the same addresses
 * for the same reason. A test that injected into a DIFFERENT image could not
 * do this and would have to write code into the target.
 *
 * It signals a NAMED event rather than touching memory, so the proof that it
 * ran is something the child observes for itself rather than something the
 * parent infers. */
static DWORD WINAPI RemoteBody(LPVOID Unused)
{
    HANDLE Go;
    (void)Unused;
    Say("[spawn32] remote thread: running INSIDE the child\n");
    Go = CreateEventW(NULL, TRUE, FALSE, S32_EVENT_GO);
    if (Go) {
        SetEvent(Go);
        CloseHandle(Go);
    }
    return S32_REMOTE_MAGIC;
}

static DWORD RunChild(void)
{
    HANDLE Ready, Go, Done;
    DWORD waited;

    Say("[spawn32] child: running\n");

    /* Announce that the child's own code is executing. Until this fires the
     * parent must not inject: a target whose loader has not finished is the
     * INITIAL-thread case, a different path entirely, and racing the two would
     * make this guest test whichever one won. */
    Ready = CreateEventW(NULL, TRUE, FALSE, S32_EVENT_READY);
    Go = CreateEventW(NULL, TRUE, FALSE, S32_EVENT_GO);
    if (!Ready || !Go) {
        Say("[spawn32] child: could not create its events\n");
        return S32_CHILD_NOSIGNAL;
    }
    /* Publish RemoteBody for a parent of another width (S32_BODY_MAP). The
     * mapping lives as long as this process: the handle is never closed. */
    {
        HANDLE Map = CreateFileMappingW(INVALID_HANDLE_VALUE, NULL, PAGE_READWRITE, 0,
                                        sizeof(ULONGLONG), S32_BODY_MAP);
        ULONGLONG *View = Map ? (ULONGLONG *)MapViewOfFile(Map, FILE_MAP_WRITE, 0, 0, 0) : NULL;
        if (View)
            *View = (ULONGLONG)(ULONG_PTR)RemoteBody;
    }
    SetEvent(Ready);

    waited = WaitForSingleObject(Go, CHILD_WAIT_MS);
    if (waited != WAIT_OBJECT_0) {
        SayHex("[spawn32] child: nothing signalled it, wait", waited);
        return S32_CHILD_NOSIGNAL;
    }
    Say("[spawn32] child: saw the injected thread's signal\n");

    /* Hold the process open until the parent has read the injected thread's
     * exit code -- see S32_EVENT_DONE. A timeout here is not a failure of the
     * thing under test, so it still exits CHILD_MAGIC and lets the parent's
     * own rungs decide. */
    Done = CreateEventW(NULL, TRUE, FALSE, S32_EVENT_DONE);
    if (Done) {
        WaitForSingleObject(Done, CHILD_WAIT_MS);
        CloseHandle(Done);
    }
    return S32_CHILD_MAGIC;
}

/* Start <windir><Rel><Args>. FALSE (and said why) if it could not be. */
static BOOL StartForeignChild(const WCHAR *Rel, const WCHAR *Args, PROCESS_INFORMATION *pi)
{
    WCHAR cmd[MAX_PATH * 2];
    STARTUPINFOW si;
    DWORD n, i, j;
    BYTE *z = (BYTE *)&si;

    for (i = 0; i < sizeof(si); i++)
        z[i] = 0;
    si.cb = sizeof(si);
    si.dwFlags = STARTF_USESHOWWINDOW;
    si.wShowWindow = SW_HIDE;

    n = GetWindowsDirectoryW(cmd, MAX_PATH);
    if (!n || n >= MAX_PATH)
        return FALSE;
    for (j = 0; Rel[j]; j++)
        cmd[n++] = Rel[j];
    for (j = 0; Args[j]; j++)
        cmd[n++] = Args[j];
    cmd[n] = 0;

    if (!CreateProcessW(NULL, cmd, NULL, NULL, FALSE, 0, NULL, NULL, &si, pi)) {
        SayHex("[spawn32] foreign child CreateProcessW FAILED, GetLastError", GetLastError());
        return FALSE;
    }
    return TRUE;
}

/* Start <windir><Rel><Args>, wait, and compare its exit code. 0 = as expected. */
static int RunForeignChild(const WCHAR *Rel, const WCHAR *Args, DWORD Want)
{
    PROCESS_INFORMATION pi;
    DWORD code = 0;

    if (!StartForeignChild(Rel, Args, &pi))
        return -1;
    if (WaitForSingleObject(pi.hProcess, CHILD_WAIT_MS) != WAIT_OBJECT_0) {
        Say("[spawn32] foreign child did not exit\n");
        TerminateProcess(pi.hProcess, 1);
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
        return -1;
    }
    GetExitCodeProcess(pi.hProcess, &code);
    CloseHandle(pi.hThread);
    CloseHandle(pi.hProcess);
    if (code != Want) {
        SayHex("[spawn32] foreign child exit code", code);
        return -1;
    }
    return 0;
}

/* Rung 16's images. Static, so they start zeroed with no memset (this guest has no CRT). */
static BYTE g_DosCom[] = { 0xB8, 0x07, 0x4C, 0xCD, 0x21 }; /* mov ax,4C07h; int 21h */
static BYTE g_DosMz[0x40];
static BYTE g_Ne16[0x100];

/* Write <Name> beside this exe and try to start it. 0 = it failed with ERROR_BAD_EXE_FORMAT.
 * Beside the exe because that directory is the one file32 proves writable: %windir%\TEMP
 * refused with ERROR_ACCESS_DENIED on the livecd (run 20261213-071932-3Y1zKu). */
static int ExpectBadFormat(const WCHAR *Name, const BYTE *Image, DWORD Size)
{
    WCHAR path[MAX_PATH];
    STARTUPINFOW si;
    PROCESS_INFORMATION pi;
    HANDLE h;
    DWORD n, i, err, wrote = 0;
    BYTE *z = (BYTE *)&si;

    n = GetModuleFileNameW(NULL, path, MAX_PATH - 40);
    if (!n || n >= MAX_PATH - 40)
        return -1;
    while (n && path[n - 1] != L'\\')
        n--;
    if (!n)
        return -1;
    for (i = 0; Name[i]; i++)
        path[n++] = Name[i];
    path[n] = 0;
    h = CreateFileW(path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, NULL);
    if (h == INVALID_HANDLE_VALUE) {
        SayHex("[spawn32] rung16 cannot write the image, GetLastError", GetLastError());
        return -1;
    }
    WriteFile(h, Image, Size, &wrote, NULL);
    CloseHandle(h);
    if (wrote != Size)
        return -1;

    for (i = 0; i < sizeof(si); i++)
        z[i] = 0;
    si.cb = sizeof(si);
    SetLastError(0);
    if (CreateProcessW(path, NULL, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi)) {
        Say("[spawn32] rung16 a DOS/16-bit image STARTED\n");
        TerminateProcess(pi.hProcess, 1);
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
        DeleteFileW(path);
        return -1;
    }
    err = GetLastError();
    DeleteFileW(path);
    if (err != ERROR_BAD_EXE_FORMAT) {
        SayHex("[spawn32] rung16 wrong error (want 193 ERROR_BAD_EXE_FORMAT)", err);
        return -1;
    }
    return 0;
}

static int RunNo16Bit(void)
{
    IMAGE_DOS_HEADER *dos = (IMAGE_DOS_HEADER *)g_DosMz;
    DWORD i;

    /* MZ-only DOS exe: a 2-paragraph header, the code right after it. */
    dos->e_magic = IMAGE_DOS_SIGNATURE;
    dos->e_cblp = 0x20 + sizeof(g_DosCom);
    dos->e_cp = 1;
    dos->e_cparhdr = 2;
    dos->e_maxalloc = 0xFFFF;
    dos->e_sp = 0x100;
    for (i = 0; i < sizeof(g_DosCom); i++)
        g_DosMz[0x20 + i] = g_DosCom[i];
    /* NE: the same stub, e_lfanew naming an "NE" header whose ne_exetyp is 2
     * (Windows) -- the 16-bit Windows case (STATUS_INVALID_IMAGE_WIN_16). */
    for (i = 0; i < 0x20 + sizeof(g_DosCom); i++)
        g_Ne16[i] = g_DosMz[i];
    dos = (IMAGE_DOS_HEADER *)g_Ne16;
    dos->e_cblp = 0;
    dos->e_cp = 2;
    dos->e_lfarlc = 0x40;
    dos->e_lfanew = 0x80;
    g_Ne16[0x80] = 'N';
    g_Ne16[0x81] = 'E';
    g_Ne16[0x80 + 0x36] = 2;

#ifdef _WIN64
    if (ExpectBadFormat(L"s64dos.com", g_DosCom, sizeof(g_DosCom)) != 0 ||
        ExpectBadFormat(L"s64dosmz.exe", g_DosMz, 0x20 + sizeof(g_DosCom)) != 0 ||
        ExpectBadFormat(L"s64ne16.exe", g_Ne16, sizeof(g_Ne16)) != 0)
#else
    if (ExpectBadFormat(L"s32dos.com", g_DosCom, sizeof(g_DosCom)) != 0 ||
        ExpectBadFormat(L"s32dosmz.exe", g_DosMz, 0x20 + sizeof(g_DosCom)) != 0 ||
        ExpectBadFormat(L"s32ne16.exe", g_Ne16, sizeof(g_Ne16)) != 0)
#endif
        return -1;
    return 0;
}

#ifdef _WIN64

/* Rung 10: CreateRemoteThread from this x86-64 process into a RUNNING 32-bit
 * one -- the 32-bit build of this very file in its child role, whose
 * RemoteBody address it publishes (S32_BODY_MAP). The same proof as rungs 6-7
 * and 4-5 for the same-width case: the body's own return value, and the
 * child's own observation that it ran. Under FEX on arm64 the request crosses
 * wowx64 (translated to the target's native shape) and then the child's
 * native loader (handed to its wow64.dll as a 32-bit thread); natively on
 * amd64 only the second. 0 = passed. */
static int RunRemoteInto32(void)
{
    PROCESS_INFORMATION pi;
    HANDLE hReady, hDone, hMap, hRemote;
    ULONGLONG *View, Body = 0;
    DWORD Tid = 0, Code = 0;
    int Verdict = -1;

    hReady = CreateEventW(NULL, TRUE, FALSE, S32_EVENT_READY);
    hDone = CreateEventW(NULL, TRUE, FALSE, S32_EVENT_DONE);
    if (!hReady || !hDone)
        return -1;
    if (!StartForeignChild(L"\\syswow64\\spawn32.exe", CHILD_ARG, &pi))
        goto out;
    if (WaitForSingleObject(hReady, CHILD_WAIT_MS) != WAIT_OBJECT_0) {
        Say("[spawn32] rung10 32-bit child never signalled READY\n");
        goto kill;
    }
    hMap = OpenFileMappingW(FILE_MAP_READ, FALSE, S32_BODY_MAP);
    View = hMap ? (ULONGLONG *)MapViewOfFile(hMap, FILE_MAP_READ, 0, 0, 0) : NULL;
    if (View)
        Body = *View;
    if (!Body || Body > 0xFFFFFFFFull) {
        SayHex("[spawn32] rung10 32-bit child published no RemoteBody, low half", (DWORD)Body);
        goto kill;
    }
    hRemote = CreateRemoteThread(pi.hProcess, NULL, 0, (LPTHREAD_START_ROUTINE)(ULONG_PTR)Body,
                                 NULL, 0, &Tid);
    if (!hRemote) {
        SayHex("[spawn32] rung10 CreateRemoteThread into the 32-bit child FAILED, GetLastError",
               GetLastError());
        goto kill;
    }
    if (WaitForSingleObject(hRemote, CHILD_WAIT_MS) != WAIT_OBJECT_0 ||
        !GetExitCodeThread(hRemote, &Code) || Code != S32_REMOTE_MAGIC) {
        SayHex("[spawn32] rung10 remote 32-bit thread did not complete, code", Code);
        CloseHandle(hRemote);
        goto kill;
    }
    CloseHandle(hRemote);
    SetEvent(hDone);
    if (WaitForSingleObject(pi.hProcess, CHILD_WAIT_MS) != WAIT_OBJECT_0 ||
        !GetExitCodeProcess(pi.hProcess, &Code) || Code != S32_CHILD_MAGIC) {
        SayHex("[spawn32] rung10 32-bit child did not see the injected thread, code", Code);
        goto kill;
    }
    Verdict = 0;
    goto close;
kill:
    TerminateProcess(pi.hProcess, 1);
close:
    CloseHandle(pi.hThread);
    CloseHandle(pi.hProcess);
out:
    CloseHandle(hReady);
    CloseHandle(hDone);
    return Verdict;
}

/* The 64-bit loader-list and export-table walk of another process, through
 * ReadProcessMemory only: rung 11 has to name a routine in a process whose
 * modules it does not share (a native one, under FEX). PEB.Ldr 0x18,
 * InLoadOrderModuleList 0x10, entry DllBase 0x30, BaseDllName 0x58/0x60. */
typedef LONG (WINAPI *NtQueryInformationProcessFn)(HANDLE, ULONG, PVOID, ULONG, PULONG);
typedef struct {
    LONG ExitStatus;
    PVOID PebBaseAddress;
    ULONG_PTR AffinityMask;
    LONG BasePriority;
    ULONG_PTR UniqueProcessId;
    ULONG_PTR InheritedFromUniqueProcessId;
} S64_PBI;

static BOOL Rd(HANDLE P, ULONGLONG At, void *Out, SIZE_T Len)
{
    SIZE_T Done = 0;
    return ReadProcessMemory(P, (LPCVOID)(ULONG_PTR)At, Out, Len, &Done) && Done == Len;
}

/* -nostdlib: no memcmp. */
static int SameBytes(const char *A, const char *B, unsigned N)
{
    while (N--)
        if (*A++ != *B++)
            return 0;
    return 1;
}

static WCHAR Lower(WCHAR c)
{
    return (c >= L'A' && c <= L'Z') ? (WCHAR)(c - L'A' + L'a') : c;
}

static ULONGLONG RemoteModule(HANDLE P, ULONGLONG Peb, const WCHAR *Name)
{
    ULONGLONG Ldr = 0, Head, Cur = 0, Base, Buf;
    USHORT Len;
    WCHAR W[32];
    unsigned n = 0, i, Guard;

    while (Name[n])
        n++;
    if (!Rd(P, Peb + 0x18, &Ldr, 8) || !Ldr)
        return 0;
    Head = Ldr + 0x10;
    if (!Rd(P, Head, &Cur, 8))
        return 0;
    for (Guard = 0; Cur && Cur != Head && Guard < 512; Guard++) {
        if (Rd(P, Cur + 0x30, &Base, 8) && Rd(P, Cur + 0x58, &Len, 2) &&
            Rd(P, Cur + 0x60, &Buf, 8) && Len == n * 2 && n <= 32 && Rd(P, Buf, W, Len)) {
            for (i = 0; i < n && Lower(W[i]) == Lower(Name[i]); i++)
                ;
            if (i == n)
                return Base;
        }
        if (!Rd(P, Cur, &Cur, 8))
            break;
    }
    return 0;
}

static ULONGLONG RemoteExport(HANDLE P, ULONGLONG Base, const char *Name)
{
    DWORD Lfanew = 0, Dir[2], Exp[10], i, NameRva, FnRva;
    USHORT Ord;
    char Got[64];
    unsigned n = 0;

    while (Name[n])
        n++;
    /* PE32+: OptionalHeader at e_lfanew + 24, DataDirectory[EXPORT] at +112. */
    if (!Rd(P, Base + 0x3C, &Lfanew, 4) || !Rd(P, Base + Lfanew + 24 + 112, Dir, 8) || !Dir[0] ||
        !Rd(P, Base + Dir[0], Exp, sizeof(Exp)))
        return 0;
    /* Exp[6] NumberOfNames, [7] AddressOfFunctions, [8] AddressOfNames, [9] AddressOfNameOrdinals */
    for (i = 0; i < Exp[6]; i++) {
        if (!Rd(P, Base + Exp[8] + i * 4, &NameRva, 4) || !Rd(P, Base + NameRva, Got, n + 1))
            return 0;
        if (Got[n] == 0 && SameBytes(Got, Name, n)) {
            if (!Rd(P, Base + Exp[9] + i * 2, &Ord, 2) || !Rd(P, Base + Exp[7] + Ord * 4, &FnRva, 4))
                return 0;
            return Base + FnRva;
        }
    }
    return 0;
}

/* Rung 11: CreateRemoteThread from this x86-64 process into a RUNNING NATIVE
 * one. Under FEX on arm64 the only native process a guest can reach is one
 * that already exists -- its redirected system32 cannot name a native exe to
 * spawn -- so the target is our own parent, winlogon. The routine is the
 * target's native kernel32 GetCurrentProcessId, found through its loader list:
 * a body with no side effect whose exit code proves it ran IN the target. On
 * amd64 the target is the same machine, which is the oracle that the rung
 * itself is right. 0 = passed. */
static int RunRemoteIntoNative(void)
{
    NtQueryInformationProcessFn Query = (NtQueryInformationProcessFn)
        GetProcAddress(GetModuleHandleW(L"ntdll.dll"), "NtQueryInformationProcess");
    S64_PBI Self, Target;
    HANDLE P, hRemote;
    ULONGLONG K32, Routine;
    DWORD Tid = 0, Code = 0;
    int Verdict = -1;

    if (!Query || Query(GetCurrentProcess(), 0, &Self, sizeof(Self), NULL) < 0) {
        Say("[spawn32] rung11 cannot query this process\n");
        return -1;
    }
    P = OpenProcess(PROCESS_ALL_ACCESS, FALSE, (DWORD)Self.InheritedFromUniqueProcessId);
    if (!P) {
        SayHex("[spawn32] rung11 OpenProcess(parent) FAILED, GetLastError", GetLastError());
        return -1;
    }
    if (Query(P, 0, &Target, sizeof(Target), NULL) < 0 ||
        !(K32 = RemoteModule(P, (ULONGLONG)(ULONG_PTR)Target.PebBaseAddress, L"kernel32.dll")) ||
        !(Routine = RemoteExport(P, K32, "GetCurrentProcessId"))) {
        Say("[spawn32] rung11 cannot find the parent's kernel32!GetCurrentProcessId\n");
        goto out;
    }
    hRemote = CreateRemoteThread(P, NULL, 0, (LPTHREAD_START_ROUTINE)(ULONG_PTR)Routine, NULL, 0, &Tid);
    if (!hRemote) {
        SayHex("[spawn32] rung11 CreateRemoteThread into the parent FAILED, GetLastError", GetLastError());
        goto out;
    }
    if (WaitForSingleObject(hRemote, CHILD_WAIT_MS) != WAIT_OBJECT_0 || !GetExitCodeThread(hRemote, &Code) ||
        Code != (DWORD)Self.InheritedFromUniqueProcessId) {
        SayHex("[spawn32] rung11 remote thread in the parent returned", Code);
        CloseHandle(hRemote);
        goto out;
    }
    CloseHandle(hRemote);
    Verdict = 0;
out:
    CloseHandle(P);
    return Verdict;
}

/* Rung 12: this process maps no native kernel32 or msvcrt. An x86-64 guest's
 * Win32 is the guest's own; a native kernel32 here registered the process with
 * csrss and wrote the shared PEB a second time (it came in through msvcrt,
 * which ntdll's old CRT forwarders loaded). Every image whose machine is not
 * x86-64 is named by its export directory and checked; on amd64 there are
 * none, so the rung is vacuous there and says so. 0 = passed. */
static int CheckNoNativeBaggage(void)
{
    MEMORY_BASIC_INFORMATION Mbi;
    BYTE *At = 0;
    int Foreign = 0, Verdict = 0;

    while (VirtualQuery(At, &Mbi, sizeof(Mbi)) == sizeof(Mbi)) {
        BYTE *Base = (BYTE *)Mbi.AllocationBase;
        if (Mbi.Type == MEM_IMAGE && Mbi.BaseAddress == Mbi.AllocationBase &&
            Base[0] == 'M' && Base[1] == 'Z') {
            BYTE *Nt = Base + *(DWORD *)(Base + 0x3C);
            if (*(USHORT *)(Nt + 4) != 0x8664) {
                DWORD ExpRva = *(DWORD *)(Nt + 24 + 112);
                const char *Name = ExpRva ? (const char *)(Base + *(DWORD *)(Base + ExpRva + 12)) : "?";
                char L[16];
                int i;
                for (i = 0; i < 15 && Name[i]; i++)
                    L[i] = (Name[i] >= 'A' && Name[i] <= 'Z') ? (char)(Name[i] + 32) : Name[i];
                L[i] = 0;
                Say("[spawn32] rung12 native image: ");
                Say(Name);
                Say("\n");
                Foreign++;
                if (SameBytes(L, "kernel32.dll", 13) || SameBytes(L, "msvcrt.dll", 11))
                    Verdict = -1;
            }
        }
        At = (BYTE *)Mbi.BaseAddress + Mbi.RegionSize;
        if ((ULONG_PTR)At < (ULONG_PTR)Mbi.BaseAddress)
            break;
    }
    if (!Foreign)
        Say("[spawn32] rung12 no native images (not under emulation)\n");
    return Verdict;
}

/* Rung 14: TerminateProcess ends an emulated process that is busy RUNNING
 * guest code -- 32-bit and x86-64 -- and its handle signals with the exit code
 * it was killed with. Once a 32-bit guest stuck after a data-section map
 * appeared to outlive its own termination (a mutex it held was still held
 * minutes later); this measures it rather than inferring it. 0 = passed. */
static int KillSpinningChild(const WCHAR *Rel)
{
    PROCESS_INFORMATION pi;
    HANDLE Spinning;
    DWORD Code = 0, Waited;
    int Verdict = 0;

    Spinning = CreateEventW(NULL, TRUE, FALSE, S32_EVENT_SPIN);
    if (!Spinning || !StartForeignChild(Rel, SPIN_ARG, &pi)) {
        Say("[spawn32] rung14 could not start the spinning child\n");
        if (Spinning)
            CloseHandle(Spinning);
        return -1;
    }
    Waited = WaitForSingleObject(Spinning, CHILD_WAIT_MS);
    if (Waited != WAIT_OBJECT_0)
        SayHex("[spawn32] rung14 child never said it was spinning, wait", Waited);
    if (!TerminateProcess(pi.hProcess, S64_KILLED)) {
        SayHex("[spawn32] rung14 TerminateProcess FAILED, GetLastError", GetLastError());
        Verdict = -1;
    } else if ((Waited = WaitForSingleObject(pi.hProcess, 10000)) != WAIT_OBJECT_0) {
        SayHex("[spawn32] rung14 killed child is still alive 10 s later, wait", Waited);
        Verdict = -1;
    } else if (!GetExitCodeProcess(pi.hProcess, &Code) || Code != S64_KILLED) {
        SayHex("[spawn32] rung14 killed child's exit code", Code);
        Verdict = -1;
    }
    if (Waited != WAIT_OBJECT_0 && Verdict == 0)
        Verdict = -1; /* it never got to spinning: not the case under test */
    CloseHandle(pi.hThread);
    CloseHandle(pi.hProcess);
    CloseHandle(Spinning);
    return Verdict;
}

/* Rung 13: a NATIVE child, which creates threads back in THIS process. Under
 * FEX on arm64, system32\xinject.exe is an arm64 program: starting it is an
 * x86-64 guest creating a native child, and its CreateRemoteThread and
 * RtlCreateUserThread into us are a native process creating threads in an
 * x86-64 guest -- both shapes running InjectedBody, x86-64 code. On amd64 it is
 * an amd64 program and all of it is native, the oracle. xinject's own exit
 * code grades its half (XInject.c); the count here says the body really ran
 * HERE, once per thread. 0 = passed. */
static volatile LONG g_Injected;

static DWORD WINAPI InjectedBody(LPVOID Param)
{
    InterlockedIncrement(&g_Injected);
    /* Not a return: the RtlCreateUserThread shape has no kernel32 frame to
     * return into on every target, and ExitThread is the same on all of them. */
    ExitThread((DWORD)(ULONG_PTR)Param + 1);
}

static void AppendHex(WCHAR *Buf, DWORD *n, ULONGLONG v)
{
    static const WCHAR Digits[] = L"0123456789abcdef";
    int Shift;
    Buf[(*n)++] = L' ';
    for (Shift = 60; Shift > 0 && !((v >> Shift) & 0xf); Shift -= 4)
        ;
    for (; Shift >= 0; Shift -= 4)
        Buf[(*n)++] = Digits[(v >> Shift) & 0xf];
    Buf[*n] = 0;
}

static int RunNativeInjector(void)
{
    WCHAR Args[64];
    DWORD n = 0;
    g_Injected = 0;
    AppendHex(Args, &n, GetCurrentProcessId());
    AppendHex(Args, &n, (ULONG_PTR)InjectedBody);
    if (RunForeignChild(L"\\system32\\xinject.exe", Args, S32_PASS) != 0)
        return -1;
    if (g_Injected != 2) {
        SayHex("[spawn32] rung13 InjectedBody ran here this many times", (DWORD)g_Injected);
        return -1;
    }
    return 0;
}
#endif

static DWORD RunParent(void)
{
    WCHAR cmdline[560];
    STARTUPINFOW si;
    PROCESS_INFORMATION pi;
    DWORD code = 0, waited, remoteTid = 0, remoteCode = 0;
    HANDLE hReady = NULL, hRemote = NULL, hDone = NULL;
    BOOL isWow = FALSE;
    int i;

    for (i = 0; i < (int)sizeof(si); i++)
        ((BYTE *)&si)[i] = 0;
    for (i = 0; i < (int)sizeof(pi); i++)
        ((BYTE *)&pi)[i] = 0;
    si.cb = sizeof(si);

    if (!BuildChildCmdline(cmdline, 560)) {
        Say("[spawn32] could not build the child command line\n");
        return S32_FAIL_MODPATH;
    }

    /* CREATE_SUSPENDED so rungs 2 and 3 have something to look at. A child
     * that ran to completion first would make IsWow64Process a race against a
     * dead process rather than a question about a live one. */
    if (!CreateProcessW(NULL, cmdline, NULL, NULL, FALSE, CREATE_SUSPENDED,
                        NULL, NULL, &si, &pi)) {
        SayHex("[spawn32] rung1 CreateProcessW FAILED, GetLastError", GetLastError());
        Say("[spawn32] rung1 a 32-bit guest cannot start a process\n");
        return S32_FAIL_CREATE;
    }
    Say("[spawn32] rung1 CreateProcessW OK\n");
    SayHex("[spawn32] child pid", pi.dwProcessId);

#ifdef _WIN64
    /* spawn64.exe: the child is this same x86-64 image, so it must NOT be a
     * WoW64 process -- an x86-64 process is not one, on Windows ARM64 any more
     * than on amd64. Under FEX this checks that the guest's CreateProcess made
     * an x86-64 process (wowx64), not a 32-bit one. */
    if (!IsWow64Process(pi.hProcess, &isWow) || isWow) {
        Say("[spawn32] rung2 x86-64 child reports as a WoW64 process\n");
#else
    if (!IsWow64Process(pi.hProcess, &isWow) || !isWow) {
        Say("[spawn32] rung2 child is NOT a WoW64 process\n");
#endif
        TerminateProcess(pi.hProcess, 1);
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
        return S32_FAIL_NOT_WOW64;
    }
    Say("[spawn32] rung2 child is a 32-bit guest OK\n");

    /* (DWORD)-1 is the documented failure return; 0 would mean it was not
     * suspended, which after CREATE_SUSPENDED is just as wrong. */
    if (ResumeThread(pi.hThread) == (DWORD)-1) {
        SayHex("[spawn32] rung3 ResumeThread FAILED, GetLastError", GetLastError());
        TerminateProcess(pi.hProcess, 1);
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
        return S32_FAIL_RESUME;
    }
    Say("[spawn32] rung3 ResumeThread OK\n");

    /* rung 6: CreateRemoteThread into a RUNNING 32-bit process. Sequenced here
     * rather than at the end because the child is waiting on it -- and gated on
     * the child's READY event, because injecting into a target whose loader has
     * not finished is the initial-thread path instead, and a race between the
     * two would silently test the wrong one. */
    hReady = CreateEventW(NULL, TRUE, FALSE, S32_EVENT_READY);
    if (!hReady || WaitForSingleObject(hReady, CHILD_WAIT_MS) != WAIT_OBJECT_0) {
        Say("[spawn32] rung6 child never signalled READY\n");
        TerminateProcess(pi.hProcess, 1);
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
        return S32_FAIL_READY;
    }

    /* DONE must exist BEFORE the child can look for it, and must outlive the
     * child's wait. A named event dies with its last handle: creating it after
     * rung 7, setting it and closing it at once let a child that reached its own
     * CreateEventW a moment later get a FRESH, unsignalled event -- it then sat
     * out its whole 30s wait while ours on its exit ran out too, and the ladder
     * reported 0xBAE4 for a race in this file (four gates on 2026-10-04). */
    hDone = CreateEventW(NULL, TRUE, FALSE, S32_EVENT_DONE);

    hRemote = CreateRemoteThread(pi.hProcess, NULL, 0, RemoteBody, NULL, 0, &remoteTid);
    if (!hRemote) {
        SayHex("[spawn32] rung6 CreateRemoteThread FAILED, GetLastError", GetLastError());
        TerminateProcess(pi.hProcess, 1);
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
        if (hDone)
            CloseHandle(hDone);
        return S32_FAIL_REMOTE;
    }
    SayHex("[spawn32] rung6 CreateRemoteThread OK, tid", remoteTid);

    /* rung 7: it RAN, not merely got created. The exit code proves the body
     * executed to its return; the child's own verdict proves the signal
     * arrived. Two independent observers of the same event, which is what
     * separates "a thread object exists" from "a thread ran guest code". */
    if (WaitForSingleObject(hRemote, CHILD_WAIT_MS) != WAIT_OBJECT_0 ||
        !GetExitCodeThread(hRemote, &remoteCode) ||
        remoteCode != S32_REMOTE_MAGIC) {
        SayHex("[spawn32] rung7 remote thread did not complete, code", remoteCode);
        TerminateProcess(pi.hProcess, 1);
        CloseHandle(hRemote);
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
        if (hDone)
            CloseHandle(hDone);
        return S32_FAIL_REMOTE_RUN;
    }
    Say("[spawn32] rung7 remote thread ran to completion OK\n");
    CloseHandle(hRemote);

    /* Release the child now that rung 7 has its answer. */
    if (hDone)
        SetEvent(hDone);

    waited = WaitForSingleObject(pi.hProcess, CHILD_WAIT_MS);
    if (waited != WAIT_OBJECT_0) {
        SayHex("[spawn32] rung4 child did not exit, wait", waited);
        TerminateProcess(pi.hProcess, 1);
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
        if (hDone)
            CloseHandle(hDone);
        return S32_FAIL_WAIT;
    }
    Say("[spawn32] rung4 child exited OK\n");

    if (!GetExitCodeProcess(pi.hProcess, &code) || code != S32_CHILD_MAGIC) {
        SayHex("[spawn32] rung5 wrong child exit code", code);
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
        if (hDone)
            CloseHandle(hDone);
        return S32_FAIL_EXITCODE;
    }
    Say("[spawn32] rung5 child exit code intact OK\n");

    CloseHandle(pi.hThread);
    CloseHandle(pi.hProcess);
    if (hDone)
        CloseHandle(hDone);
    /* READY dies with its last handle, so a later child (rung 10) creates a
     * fresh, unsignalled one instead of finding this child's still set. */
    CloseHandle(hReady);
    /* rung 15, both widths: a system program by its system32 path, as a `.bat`
     * association or system() names it. */
    if (RunForeignChild(L"\\system32\\cmd.exe", L" /c exit 7", 7) != 0)
        return S32_FAIL_CMD;
    Say("[spawn32] rung15 system32\\cmd.exe /c exit 7 returned 7 OK\n");
    if (RunNo16Bit() != 0)
        return S32_FAIL_16BIT;
    Say("[spawn32] rung16 DOS .com, DOS MZ and Win16 NE images fail with ERROR_BAD_EXE_FORMAT OK\n");
#ifdef _WIN64
    /* rungs 8-9, x86-64 only: children of the OTHER machines. Under FEX on
     * arm64 the x86-64 kernel32's initial-thread CONTEXT names its own x86-64
     * start thunk, which means nothing in either child; natively on amd64 these
     * are the plain cases and say the rungs themselves are right. */
    if (RunForeignChild(L"\\syswow64\\hello32.exe", L"", 0x600D) != 0)
        return S64_FAIL_GUEST32;
    Say("[spawn32] rung9 32-bit child (hello32) OK\n");
    if (RunRemoteInto32() != 0)
        return S64_FAIL_REMOTE32;
    Say("[spawn32] rung10 CreateRemoteThread into a running 32-bit child OK\n");
    if (RunRemoteIntoNative() != 0)
        return S64_FAIL_REMOTENAT;
    Say("[spawn32] rung11 CreateRemoteThread into a running native process OK\n");
    if (CheckNoNativeBaggage() != 0)
        return S64_FAIL_BAGGAGE;
    Say("[spawn32] rung12 no native kernel32/msvcrt in this process OK\n");
    if (RunNativeInjector() != 0)
        return S64_FAIL_NATIVE;
    Say("[spawn32] rung13 native child created threads in this process OK\n");
    if (KillSpinningChild(L"\\syswow64\\spawn32.exe") != 0 ||
        KillSpinningChild(L"\\system32\\spawn64.exe") != 0)
        return S64_FAIL_KILL;
    Say("[spawn32] rung14 TerminateProcess ends a spinning 32-bit and x86-64 guest OK\n");
#endif
    return S32_PASS;
}

/* Rung 14's child. Checked before the guard mutex is touched, so it never
 * takes a role in the parent/child protocol; were the marker lost, the guard
 * would make it a plain child, never a second parent. */
static void Spin(void)
{
    volatile ULONG_PTR Turns = 0;
    HANDLE Spinning = CreateEventW(NULL, TRUE, FALSE, S32_EVENT_SPIN);
    if (Spinning)
        SetEvent(Spinning);
    for (;;)
        Turns++;
}

int start(void) /* i386 symbol _start (-e _start); x64 symbol start (-e start) */
{
    if (HasMarker(SPIN_ARG))
        Spin();
    DWORD verdict = IsChildInvocation() ? RunChild() : RunParent();
    SayHex("[spawn32] verdict", verdict);
    ExitProcess(verdict);
    return (int)verdict;
}
