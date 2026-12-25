/* fgswitch - a window must be able to take the foreground after the input desktop went away
 * and came back.
 *
 * win32k records which desktop a message queue is the foreground queue of, and refused to make
 * a queue foreground while that record was set, even for another desktop and even when nothing
 * was foreground any more. Activating a window of such a queue then asked for the foreground
 * again and again until the kernel stack was gone (bugcheck 0x7F, parameter 1 = 8).
 *
 * "elsewhere": the window becomes foreground while the second desktop has the input, so its
 *              queue is recorded there. Back on the first desktop another window takes the
 *              foreground and exits; then the window is activated.
 * "away":      the window is foreground on the first desktop. The input moves to the second,
 *              where two windows take the foreground in turn; then the first window is
 *              activated. A test killed before it switches back leaves this behind.
 * Each activates the window twice: the first makes it its queue's active window, and only with
 * that already so does the next one go round the loop. It also takes a foreground queue that is
 * not the one before it, so other windows stay alive. While away, only surviving counts: a window
 * that is not on the input desktop need not become foreground.
 *
 * "hidden":    a window on the desktop that is not shown is activated. It must not become
 *              foreground: the shown desktop keeps its own, and the hidden one has none.
 *
 * "deleted":   the window becomes foreground while a third desktop has the input, so its queue is
 *              recorded there. That desktop's last handle here is then closed, and the window is
 *              activated. win32k must not follow the record to freed memory. Only a boot with the
 *              tripwire SPECIALPOOL=Desk is sure to catch that; without it this checks the activation.
 *
 * "churn":     a desktop is created, shown, used, left and closed, over and over. No one else may
 *              have a handle to it at the end: win32k leaked one each time it showed a desktop, so
 *              none was ever deleted.
 * "senders":   threads that are not on a desktop keep sending messages to its desktop window while it
 *              is shown, left and closed. One that waits for an answer has a reference on the window,
 *              which then outlives the desktop. Like "deleted", this needs SPECIALPOOL=Desk.
 * "orphan":    a process dies while its own desktop has the input. The desktop must live until the
 *              input is taken back.
 */
#include <windows.h>
#include <winternl.h>

ULONG __cdecl DbgPrint(PCSTR Format, ...);
LONG WINAPI RtlAdjustPrivilege(ULONG, BOOLEAN, BOOLEAN, BOOLEAN *);

#define WM_ACTIVATE_ME (WM_APP + 1)
#define WM_GET_FOREGROUND (WM_APP + 2) /* GetForegroundWindow() on the window's thread */
#define TIMEOUT_MS 10000

struct window {
    HDESK desktop; /* NULL: the process's own */
    HWND hwnd;
    HWND root; /* the desktop window */
    HANDLE ready, thread;
};

static HDESK home, other;

/* 1 if a setup step worked; names the one that did not. */
#define STEP(what) ((what) ? 1 : (DbgPrint("[FGSWITCH] setup failed: %s\n", #what), 0))

static LRESULT CALLBACK proc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp)
{
    if (msg == WM_ACTIVATE_ME)
    {
        SetForegroundWindow(hwnd);
        return GetForegroundWindow() == hwnd;
    }
    if (msg == WM_GET_FOREGROUND)
        return (LRESULT)GetForegroundWindow();
    return DefWindowProcA(hwnd, msg, wp, lp);
}

static DWORD WINAPI window_thread(void *arg)
{
    struct window *w = arg;
    MSG msg;

    if (!w->desktop || SetThreadDesktop(w->desktop))
    {
        w->hwnd = CreateWindowA("fgswitch", "fgswitch", WS_OVERLAPPEDWINDOW | WS_VISIBLE, 50, 50,
                                200, 100, NULL, NULL, GetModuleHandleA(NULL), NULL);
        w->root = GetDesktopWindow();
    }
    SetEvent(w->ready);
    while (w->hwnd && GetMessageA(&msg, NULL, 0, 0) > 0)
        DispatchMessageA(&msg);
    return 0;
}

static int open_window(struct window *w, HDESK desktop)
{
    ZeroMemory(w, sizeof *w);
    w->desktop = desktop;
    w->ready = CreateEventA(NULL, TRUE, FALSE, NULL);
    w->thread = CreateThread(NULL, 0, window_thread, w, 0, NULL);
    WaitForSingleObject(w->ready, TIMEOUT_MS);
    return w->hwnd != NULL;
}

/* Ends the thread with its window still there, as a process that dies does. */
static void close_window(struct window *w)
{
    if (w->hwnd)
        PostThreadMessageA(GetThreadId(w->thread), WM_QUIT, 0, 0);
    WaitForSingleObject(w->thread, TIMEOUT_MS);
    CloseHandle(w->thread);
    CloseHandle(w->ready);
}

/* -1: no answer, else whether the window is foreground now. */
static int activate(const struct window *w)
{
    DWORD_PTR result = 0;

    if (!SendMessageTimeoutA(w->hwnd, WM_ACTIVATE_ME, 0, 0, SMTO_NORMAL, TIMEOUT_MS, &result))
        return -1;
    return (int)result;
}

/* A window that takes the foreground on `desktop`, then exits. */
static int pass_through(HDESK desktop)
{
    struct window w;
    int ok = open_window(&w, desktop) && activate(&w) == 1;

    close_window(&w);
    return ok;
}

static int elsewhere(void)
{
    struct window keeper, first;
    int setup, result, again, ok;

    setup = STEP(open_window(&first, NULL));
    setup &= STEP(open_window(&keeper, NULL));
    setup &= STEP(activate(&first) == 1);
    setup &= STEP(activate(&keeper) == 1);
    setup &= STEP(SwitchDesktop(other));
    DbgPrint("[FGSWITCH] elsewhere: activated away, foreground=%d\n", activate(&first));
    setup &= STEP(SwitchDesktop(home));
    setup &= STEP(activate(&keeper) == 1);
    setup &= STEP(pass_through(NULL));

    DbgPrint("[FGSWITCH] elsewhere: setup=%d, activating\n", setup);
    result = activate(&first);
    DbgPrint("[FGSWITCH] elsewhere: foreground=%d, activating again\n", result);
    again = activate(&first);
    ok = setup && result == 1 && again == 1;
    DbgPrint("[FGSWITCH] elsewhere: foreground=%d (%s)\n", again, ok ? "PASS" : "FAIL");
    close_window(&first);
    close_window(&keeper);
    return ok;
}

static int away(void)
{
    struct window first, second, third;
    int setup, result, again, home_again, ok;

    setup = STEP(open_window(&first, NULL));
    setup &= STEP(open_window(&second, other));
    setup &= STEP(open_window(&third, other));
    setup &= STEP(activate(&first) == 1);
    setup &= STEP(SwitchDesktop(other));
    setup &= STEP(activate(&second) == 1);
    setup &= STEP(activate(&third) == 1);

    DbgPrint("[FGSWITCH] away: setup=%d, activating\n", setup);
    result = activate(&first);
    DbgPrint("[FGSWITCH] away: foreground=%d, activating again\n", result);
    again = activate(&first);
    setup &= STEP(SwitchDesktop(home));
    home_again = activate(&first);
    ok = setup && result >= 0 && again >= 0 && home_again == 1;
    DbgPrint("[FGSWITCH] away: foreground=%d, back home=%d (%s)\n", again, home_again,
             ok ? "PASS" : "FAIL");
    close_window(&first);
    close_window(&second);
    close_window(&third);
    return ok;
}

static int hidden(void)
{
    struct window behind, shown;
    int setup, activated, back, ok;
    HWND seen_shown, seen_behind;

    setup = STEP(open_window(&behind, NULL));
    setup &= STEP(open_window(&shown, other));
    setup &= STEP(activate(&behind) == 1);
    setup &= STEP(SwitchDesktop(other));
    setup &= STEP(activate(&shown) == 1);

    DbgPrint("[FGSWITCH] hidden: setup=%d, activating\n", setup);
    activated = activate(&behind);
    seen_shown = (HWND)SendMessageA(shown.hwnd, WM_GET_FOREGROUND, 0, 0);
    seen_behind = (HWND)SendMessageA(behind.hwnd, WM_GET_FOREGROUND, 0, 0);
    setup &= STEP(SwitchDesktop(home));
    back = activate(&behind);
    ok = setup && activated == 0 && seen_shown == shown.hwnd && !seen_behind && back == 1;
    DbgPrint("[FGSWITCH] hidden: activated=%d, seen from the shown desktop=%p (want %p), "
             "from the hidden one=%p, back home=%d (%s)\n", activated, seen_shown, shown.hwnd,
             seen_behind, back, ok ? "PASS" : "FAIL");
    close_window(&behind);
    close_window(&shown);
    return ok;
}

static int deleted(void)
{
    HDESK doomed = CreateDesktopA("fgswitch_doomed", NULL, NULL, 0, GENERIC_ALL, NULL);
    struct window keeper, first;
    int setup, result, again, ok;

    setup = STEP(doomed != NULL);
    setup &= STEP(open_window(&first, NULL));
    setup &= STEP(open_window(&keeper, NULL));
    setup &= STEP(activate(&first) == 1);
    setup &= STEP(SwitchDesktop(doomed));
    /* Not foreground on the first desktop any more, so this records the queue on `doomed`. */
    setup &= STEP(activate(&keeper) >= 0);
    setup &= STEP(activate(&first) >= 0);
    setup &= STEP(SwitchDesktop(home));
    setup &= STEP(CloseDesktop(doomed));

    DbgPrint("[FGSWITCH] deleted: setup=%d, activating\n", setup);
    result = activate(&first);
    again = activate(&first);
    ok = setup && result == 1 && again == 1;
    DbgPrint("[FGSWITCH] deleted: foreground=%d, %d (%s)\n", result, again, ok ? "PASS" : "FAIL");
    close_window(&first);
    close_window(&keeper);
    return ok;
}

#define ROUNDS 12 /* few: win32k does not free a deleted desktop's heap yet */

/* Handles open on the desktop, in every process. */
static ULONG handles(HDESK desktop)
{
    PUBLIC_OBJECT_BASIC_INFORMATION info = { 0 };

    if (NtQueryObject(desktop, ObjectBasicInformation, &info, sizeof info, NULL) < 0)
        return 0;
    return info.HandleCount;
}

/* A desktop can be opened by name until win32k deletes it. */
static int deleted_by_kernel(const char *name)
{
    HDESK desktop = OpenDesktopA(name, 0, FALSE, GENERIC_ALL);

    if (desktop)
        CloseDesktop(desktop);
    return !desktop;
}

/* How many windows and other user objects the process that owns the desktop windows has. The count
 * goes down only when one is really freed, also after its handle has stopped working. */
static DWORD desktop_owner_objects(void)
{
    DWORD pid = 0, count = 0;
    HANDLE process;
    BOOLEAN was;

    /* That process runs as SYSTEM. An administrator has this privilege, but it is off. */
    RtlAdjustPrivilege(20 /* SeDebugPrivilege */, TRUE, FALSE, &was);
    GetWindowThreadProcessId(GetDesktopWindow(), &pid);
    process = OpenProcess(PROCESS_QUERY_INFORMATION, FALSE, pid);
    if (!process)
        DbgPrint("[FGSWITCH] cannot open process %lu, error %lu\n", pid, GetLastError());
    if (process)
    {
        count = GetGuiResources(process, GR_USEROBJECTS);
        CloseHandle(process);
    }
    return count;
}

static int churn(void)
{
    int round, ok = 1;
    DWORD before = desktop_owner_objects(), after;

    for (round = 0; round < ROUNDS && ok; round++)
    {
        HDESK desktop = CreateDesktopA("fgswitch_churn", NULL, NULL, 0, GENERIC_ALL, NULL);
        struct window w;
        ULONG open;

        ok = STEP(desktop != NULL) && STEP(open_window(&w, desktop));
        if (!ok)
            break;
        ok &= STEP(SwitchDesktop(desktop));
        ok &= STEP(activate(&w) == 1);
        ok &= STEP(SwitchDesktop(home));
        close_window(&w);
        open = handles(desktop);
        ok &= STEP(open == 1);
        ok &= STEP(CloseDesktop(desktop));
        ok &= STEP(deleted_by_kernel("fgswitch_churn"));
    }
    /* Each desktop has two windows of its own. Something else in that process may add a few. */
    after = desktop_owner_objects();
    DbgPrint("[FGSWITCH] churn: desktop owner's objects %lu, then %lu\n", before, after);
    ok &= STEP(before != 0 && after < before + ROUNDS / 2);
    DbgPrint("[FGSWITCH] churn: %d of %d desktops shown and closed (%s)\n", round, ROUNDS,
             ok ? "PASS" : "FAIL");
    return ok;
}

#define SENDERS 4       /* so that one is always waiting while the desktop thread answers another */
#define SENDER_ROUNDS 4 /* few, as ROUNDS */

static volatile LONG sent;

/* Sends until the window is gone. */
static DWORD WINAPI sender_thread(void *root)
{
    DWORD_PTR result;

    while (IsWindow(root))
    {
        SendMessageTimeoutA(root, WM_NULL, 0, 0, SMTO_NORMAL, TIMEOUT_MS, &result);
        InterlockedIncrement(&sent);
    }
    return 0;
}

static int senders(void)
{
    int round, i, ok = 1;

    for (round = 0; round < SENDER_ROUNDS && ok; round++)
    {
        HDESK desktop = CreateDesktopA("fgswitch_senders", NULL, NULL, 0, GENERIC_ALL, NULL);
        HANDLE threads[SENDERS];
        struct window w;

        ok = STEP(desktop != NULL) && STEP(open_window(&w, desktop)) && STEP(w.root != NULL);
        if (!ok)
            break;
        sent = 0;
        for (i = 0; i < SENDERS; i++)
            threads[i] = CreateThread(NULL, 0, sender_thread, w.root, 0, NULL);
        ok &= STEP(SwitchDesktop(desktop));
        Sleep(100);
        ok &= STEP(SwitchDesktop(home));
        close_window(&w);
        ok &= STEP(sent > 0);
        ok &= STEP(CloseDesktop(desktop));
        ok &= STEP(WaitForMultipleObjects(SENDERS, threads, TRUE, TIMEOUT_MS) == WAIT_OBJECT_0);
        for (i = 0; i < SENDERS; i++)
            CloseHandle(threads[i]);
        ok &= STEP(deleted_by_kernel("fgswitch_senders"));
        DbgPrint("[FGSWITCH] senders: round %d, %ld sent\n", round, sent);
    }
    DbgPrint("[FGSWITCH] senders: %d of %d desktops closed under fire (%s)\n", round, SENDER_ROUNDS,
             ok ? "PASS" : "FAIL");
    return ok;
}

/* The child's half of "orphan": show a desktop of its own and die there. */
static int show_and_die(void)
{
    HDESK desktop = CreateDesktopA("fgswitch_orphan", NULL, NULL, 0, GENERIC_ALL, NULL);
    struct window w;

    if (STEP(desktop != NULL) && STEP(open_window(&w, desktop)) && STEP(SwitchDesktop(desktop)) &&
        STEP(activate(&w) == 1))
        TerminateProcess(GetCurrentProcess(), 42);
    return 1;
}

static int orphan(void)
{
    char path[MAX_PATH], command[MAX_PATH + 16];
    STARTUPINFOA startup = { sizeof startup };
    PROCESS_INFORMATION child;
    struct window w;
    DWORD code = 0;
    int setup, back, ok;

    setup = STEP(open_window(&w, NULL));
    GetModuleFileNameA(NULL, path, sizeof path);
    wsprintfA(command, "\"%s\" die", path);
    if (STEP(CreateProcessA(NULL, command, NULL, NULL, FALSE, 0, NULL, NULL, &startup, &child)))
    {
        WaitForSingleObject(child.hProcess, 3 * TIMEOUT_MS);
        GetExitCodeProcess(child.hProcess, &code);
        CloseHandle(child.hThread);
        CloseHandle(child.hProcess);
    }
    setup &= STEP(code == 42);
    Sleep(500); /* the dead process's handles are closed after its exit is signalled */
    DbgPrint("[FGSWITCH] orphan: setup=%d, switching back\n", setup);
    setup &= STEP(SwitchDesktop(home));
    back = activate(&w);
    ok = setup && back == 1 && STEP(deleted_by_kernel("fgswitch_orphan"));
    DbgPrint("[FGSWITCH] orphan: back home=%d (%s)\n", back, ok ? "PASS" : "FAIL");
    close_window(&w);
    return ok;
}

int main(int argc, char **argv)
{
    WNDCLASSA wc = { 0 };
    int first_case, second_case, third_case, fourth_case, churn_case, senders_case, orphan_case, ok;

    wc.lpfnWndProc = proc;
    wc.hInstance = GetModuleHandleA(NULL);
    wc.lpszClassName = "fgswitch";
    RegisterClassA(&wc);
    if (argc > 1)
        return show_and_die();

    DbgPrint("[FGSWITCH] start: foreground=%p\n", GetForegroundWindow());
    home = OpenInputDesktop(0, FALSE, GENERIC_ALL);
    other = CreateDesktopA("fgswitch_desktop", NULL, NULL, 0, GENERIC_ALL, NULL);
    if (!home || !other)
    {
        DbgPrint("[FGSWITCH] no desktops: home=%p other=%p error=%lu\n", home, other, GetLastError());
        DbgPrint("[FGSWITCH] done VERDICT=FAIL\n");
        return 1;
    }
#ifdef AWAY_FIRST /* to see each case crash an unfixed kernel */
    second_case = away();
    first_case = elsewhere();
#else
    first_case = elsewhere();
    second_case = away();
#endif
    third_case = hidden();
    fourth_case = deleted();
    churn_case = churn();
    senders_case = senders();
    orphan_case = orphan();
    ok = first_case && second_case && third_case && fourth_case && churn_case && senders_case &&
         orphan_case;
    DbgPrint("[FGSWITCH] done VERDICT=%s\n", ok ? "PASS" : "FAIL");
    return !ok;
}
