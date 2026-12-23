/* How deep window messages nest from the kernel into a program before the system stops them.
 *
 * A window procedure makes the call that sends it the same message again. Each level is one
 * callback into user mode on one kernel stack. Windows 11 stops at 31 for each of these calls,
 * however much of its own stack the program uses per level, and the outer call still succeeds.
 * amd64 once stopped at 9: its kernel stack left 24KB for all callbacks. */
#include <windows.h>
#include <malloc.h>

#ifdef _WIN64
#define BITS "64-bit"
#else
#define BITS "32-bit"
#endif
#define WINDOWS_DEPTH 31

ULONG __cdecl DbgPrint(const char *format, ...);
LONG WINAPI NtQuerySystemInformation(ULONG, void *, ULONG, ULONG *);

enum kind { IDLE, CREATE, MOVE, PAINT };
static const char *const kinds[] = { "", "CreateWindow", "SetWindowPos", "UpdateWindow" };
static enum kind kind;
static int stack, depth, deepest;

static HWND create(DWORD style)
{
    return CreateWindowA("nestdepth", "", WS_POPUP | style, 0, 0, 40, 40, NULL, NULL, NULL, NULL);
}

/* The call that sends the message again. */
static void again(HWND hwnd)
{
    if (kind == CREATE)
    {
        HWND inner = create(0);
        if (inner) DestroyWindow(inner);
    }
    else if (kind == MOVE)
        SetWindowPos(hwnd, NULL, depth + 1, depth + 1, 40 + depth, 40, SWP_NOZORDER | SWP_NOACTIVATE);
    else if (kind == PAINT)
    {
        InvalidateRect(hwnd, NULL, TRUE);
        UpdateWindow(hwnd);
    }
}

static __declspec(noinline) void level(HWND hwnd)
{
    volatile char *used = _alloca(stack + 16);

    used[0] = used[stack] = 1;
    if (++depth > deepest) deepest = depth;
    /* A system without a limit must not run this out of its own stack. */
    if (depth < 60) again(hwnd);
    depth--;
}

static LRESULT CALLBACK nest(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp)
{
    if ((msg == WM_NCCREATE && kind == CREATE) || (msg == WM_WINDOWPOSCHANGING && kind == MOVE))
        level(hwnd);
    if (msg == WM_PAINT && kind == PAINT)
    {
        level(hwnd);
        ValidateRect(hwnd, NULL);
        return 0;
    }
    return DefWindowProcA(hwnd, msg, wp, lp);
}

static int one_kind(enum kind which, int bytes)
{
    HWND hwnd = NULL;
    int ok;

    stack = bytes;
    depth = deepest = 0;
    if (which != CREATE) hwnd = create(WS_VISIBLE);
    kind = which;
    if (which == CREATE) hwnd = create(0);
    else again(hwnd);
    kind = IDLE;
    ok = hwnd && deepest == WINDOWS_DEPTH;
    DbgPrint("[NESTDEPTH] %s " BITS " %s with %d bytes of stack a level: %d deep (Windows: %d)%s\n",
             ok ? "PASS" : "FAIL", kinds[which], bytes, deepest, WINDOWS_DEPTH, hwnd ? "" : ", no outer window");
    if (hwnd) DestroyWindow(hwnd);
    return ok;
}

static int all_kinds(void)
{
    static const int sizes[] = { 0, 4096, 12288 };
    WNDCLASSA wc = {0};
    int ok = 1, which, i;

    wc.lpfnWndProc = nest;
    wc.lpszClassName = "nestdepth";
    RegisterClassA(&wc);
    for (which = CREATE; which <= PAINT; which++)
        for (i = 0; i < 3; i++)
            ok &= one_kind(which, sizes[i]);
    return ok;
}

/* Free memory and free kernel mappings, to see what the threads' kernel stacks cost. */
static void memory(const char *when)
{
    static ULONG buffer[1 << 18];
    ULONG threads = 0, processes = 0, available, ptes, *at = buffer;

    if (sizeof(void *) == 4) return;
    if (NtQuerySystemInformation(2 /* SystemPerformanceInformation */, buffer, sizeof(buffer), NULL) < 0) return;
    available = buffer[44 / 4]; /* AvailablePages */
    ptes = buffer[136 / 4];     /* FreeSystemPtes */
    if (NtQuerySystemInformation(5 /* SystemProcessInformation */, buffer, sizeof(buffer), NULL) < 0) return;
    for (;;)
    {
        processes++;
        threads += at[1];
        if (!at[0]) break;
        at = (ULONG *)((char *)at + at[0]);
    }
    DbgPrint("[NESTDEPTH] memory %s: %lu pages available, %lu system PTEs free, %lu processes, %lu threads\n",
             when, available, ptes, processes, threads);
}

#ifdef _WIN64
#define GUI_THREADS 500
static HANDLE all_started, all_may_end;
static LONG started;

static DWORD WINAPI gui_thread(void *unused)
{
    MSG msg;

    PeekMessageA(&msg, NULL, 0, 0, PM_NOREMOVE); /* gives the thread its large kernel stack */
    if (InterlockedIncrement(&started) == GUI_THREADS) SetEvent(all_started);
    WaitForSingleObject(all_may_end, INFINITE);
    return 0;
}

/* What a busy desktop's worth of window threads takes. The memory lines show that a kernel
 * stack's reserve costs kernel mappings, not memory. */
static int many_threads(void)
{
    static HANDLE threads[GUI_THREADS];
    int i, made = 0, ok;

    all_started = CreateEventA(NULL, TRUE, FALSE, NULL);
    all_may_end = CreateEventA(NULL, TRUE, FALSE, NULL);
    memory("before the threads");
    for (i = 0; i < GUI_THREADS; i++)
    {
        threads[made] = CreateThread(NULL, 0x10000, gui_thread, NULL, STACK_SIZE_PARAM_IS_A_RESERVATION, NULL);
        if (threads[made]) made++;
    }
    ok = made == GUI_THREADS && WaitForSingleObject(all_started, 60000) == WAIT_OBJECT_0;
    memory("with the threads");
    DbgPrint("[NESTDEPTH] %s %d of %d window threads started\n", ok ? "PASS" : "FAIL", (int)started, GUI_THREADS);
    SetEvent(all_may_end);
    for (i = 0; i < made; i++)
    {
        WaitForSingleObject(threads[i], 60000);
        CloseHandle(threads[i]);
    }
    memory("without the threads");
    return ok;
}
#endif

#ifdef __x86_64__
/* The 32-bit build of this program, which goes through WoW64. */
static int run_32bit(void)
{
    char path[MAX_PATH] = "";
    STARTUPINFOA si = {sizeof(si)};
    PROCESS_INFORMATION pi;
    DWORD code = 1;

    GetSystemWindowsDirectoryA(path, sizeof(path));
    lstrcpyA(path + 2, "\\nestdepth\\nestdepth32.exe");
    if (!CreateProcessA(path, NULL, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi))
    {
        DbgPrint("[NESTDEPTH] FAIL cannot start %s: %lu\n", path, GetLastError());
        return 0;
    }
    WaitForSingleObject(pi.hProcess, INFINITE);
    GetExitCodeProcess(pi.hProcess, &code);
    CloseHandle(pi.hThread);
    CloseHandle(pi.hProcess);
    return code == 0;
}
#endif

int main(void)
{
    int ok;

    memory("start");
    ok = all_kinds();
    memory("after");
#ifdef __x86_64__
    ok &= run_32bit();
#endif
#ifdef _WIN64
    ok &= many_threads();
    DbgPrint("[NESTDEPTH] done VERDICT=%s\n", ok ? "PASS" : "FAIL");
#endif
    return !ok;
}
