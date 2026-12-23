/*
 * hooks32: a 32-bit program hooks its own threads and counts the calls.
 *
 * Every chain has two hooks. The newer one runs first and passes the call on with
 * CallNextHookEx; the older one must then run too, with the same contents. A hook set after
 * the thread started is what used to be missed: win32k told only the 64-bit half of the
 * thread about it. The program needs no input and no other process.
 *
 * Output: "[HOOKS32] <what> PASS|FAIL ..." lines, then "[HOOKS32] done PASS|FAIL".
 */
#define _WIN32_WINNT 0x0600
#include <windows.h>

ULONG __cdecl DbgPrint(PCSTR Format, ...);
#define SAY(...) DbgPrint("[HOOKS32] " __VA_ARGS__)

#define ROUNDS 5
#define WM_TEST (WM_APP + 1)
#define WM_CHANGED (WM_APP + 2)
#define TEST_LPARAM ((LPARAM)0x81234567)
#define TEST_RESULT ((LRESULT)0x89ABCDEF)

static int failures;
#define CHECK(what, ok, fmt, ...) do { \
        int good_ = (ok); \
        SAY("%s %s " fmt "\n", what, good_ ? "PASS" : "FAIL", __VA_ARGS__); \
        failures += !good_; \
    } while (0)

/* [0] the newer hook, called by win32k; [1] the older one, reached by CallNextHookEx. */
static LONG calls[2], wrong[2];
static HWND window;

static void reset(void)
{
    calls[0] = calls[1] = wrong[0] = wrong[1] = 0;
}

static void check_chain(const char *what, LONG want)
{
    CHECK(what, calls[0] == want && calls[1] == want && !wrong[0] && !wrong[1],
          "newer=%ld older=%ld want=%ld wrong=%ld/%ld", calls[0], calls[1], want, wrong[0], wrong[1]);
}

/* ---- WH_GETMESSAGE: the older hook rewrites the message, the program must see that ---- */
static LRESULT getmessage(int n, int code, WPARAM wp, LPARAM lp)
{
    MSG *msg = (MSG *)lp;
    LRESULT ret;

    if (code != HC_ACTION || msg->message != WM_TEST)
        return CallNextHookEx(NULL, code, wp, lp);
    InterlockedIncrement(&calls[n]);
    wrong[n] += msg->lParam != TEST_LPARAM || msg->wParam >= ROUNDS;
    if (n == 1)
        msg->message = WM_CHANGED;
    ret = CallNextHookEx(NULL, code, wp, lp);
    if (n == 0)
        wrong[n] += msg->message != WM_CHANGED;
    return ret;
}
static LRESULT CALLBACK getmessage0(int c, WPARAM w, LPARAM l) { return getmessage(0, c, w, l); }
static LRESULT CALLBACK getmessage1(int c, WPARAM w, LPARAM l) { return getmessage(1, c, w, l); }

/* ---- WH_MSGFILTER, through CallMsgFilter; the older hook's answer must come back ---- */
static LRESULT msgfilter(int n, int code, WPARAM wp, LPARAM lp)
{
    if (code != MSGF_USER)
        return CallNextHookEx(NULL, code, wp, lp);
    calls[n]++;
    wrong[n] += ((MSG *)lp)->message != WM_TEST || ((MSG *)lp)->lParam != TEST_LPARAM;
    return n ? 1 : CallNextHookEx(NULL, code, wp, lp);
}
static LRESULT CALLBACK msgfilter0(int c, WPARAM w, LPARAM l) { return msgfilter(0, c, w, l); }
static LRESULT CALLBACK msgfilter1(int c, WPARAM w, LPARAM l) { return msgfilter(1, c, w, l); }

/* ---- WH_CALLWNDPROC(RET) ---- */
static LONG moves[2], moves_wrong[2], calcs[2], calcs_wrong[2];

static LRESULT callwndproc(int n, int code, WPARAM wp, LPARAM lp)
{
    const CWPSTRUCT *c = (const CWPSTRUCT *)lp;

    if (code == HC_ACTION && c->hwnd == window) {
        if (c->message == WM_TEST) {
            calls[n]++;
            wrong[n] += !wp || c->lParam != TEST_LPARAM;    /* wParam: sent by this thread */
        } else if (c->message == WM_WINDOWPOSCHANGING) {
            const WINDOWPOS *p = (const WINDOWPOS *)c->lParam;
            moves[n]++;
            moves_wrong[n] += p->hwnd != window || p->cx != 210 || p->cy != 170;
        } else if (c->message == WM_NCCALCSIZE && c->wParam) {
            /* Its struct points at another one. */
            const NCCALCSIZE_PARAMS *p = (const NCCALCSIZE_PARAMS *)c->lParam;
            calcs[n]++;
            calcs_wrong[n] += p->lppos->hwnd != window || p->lppos->cx != 210;
        }
    }
    return CallNextHookEx(NULL, code, wp, lp);
}
static LRESULT CALLBACK callwndproc0(int c, WPARAM w, LPARAM l) { return callwndproc(0, c, w, l); }
static LRESULT CALLBACK callwndproc1(int c, WPARAM w, LPARAM l) { return callwndproc(1, c, w, l); }

static LRESULT callwndprocret(int n, int code, WPARAM wp, LPARAM lp)
{
    const CWPRETSTRUCT *c = (const CWPRETSTRUCT *)lp;

    if (code == HC_ACTION && c->hwnd == window && c->message == WM_TEST) {
        calls[n]++;
        wrong[n] += c->lResult != TEST_RESULT || c->lParam != TEST_LPARAM;
    }
    return CallNextHookEx(NULL, code, wp, lp);
}
static LRESULT CALLBACK callwndprocret0(int c, WPARAM w, LPARAM l) { return callwndprocret(0, c, w, l); }
static LRESULT CALLBACK callwndprocret1(int c, WPARAM w, LPARAM l) { return callwndprocret(1, c, w, l); }

/* ---- WH_CBT: the older hook moves the window being created ---- */
static LRESULT cbt(int n, int code, WPARAM wp, LPARAM lp)
{
    if (code == HCBT_CREATEWND) {
        CBT_CREATEWNDA *c = (CBT_CREATEWNDA *)lp;
        LRESULT ret;

        calls[n]++;
        wrong[n] += c->lpcs->x != 40 || c->lpcs->cx != 200 || c->lpcs->lpCreateParams != (void *)0x1234;
        if (n == 1)
            c->lpcs->x = 60;
        ret = CallNextHookEx(NULL, code, wp, lp);
        if (n == 0)
            wrong[n] += c->lpcs->x != 60;
        return ret;
    }
    return CallNextHookEx(NULL, code, wp, lp);
}
static LRESULT CALLBACK cbt0(int c, WPARAM w, LPARAM l) { return cbt(0, c, w, l); }
static LRESULT CALLBACK cbt1(int c, WPARAM w, LPARAM l) { return cbt(1, c, w, l); }

static LRESULT CALLBACK proc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp)
{
    return msg == WM_TEST ? TEST_RESULT : DefWindowProcA(hwnd, msg, wp, lp);
}

static HWND create(void)
{
    return CreateWindowExA(0, "hooks32", "hooks32", WS_OVERLAPPEDWINDOW, 40, 40, 200, 160,
                           NULL, NULL, GetModuleHandleA(NULL), (void *)0x1234);
}

/* The older hook first: the last one set is the first one called. */
static void hook(HHOOK h[2], int type, HOOKPROC newer, HOOKPROC older, DWORD thread)
{
    reset();
    h[1] = SetWindowsHookExA(type, older, NULL, thread);
    h[0] = SetWindowsHookExA(type, newer, NULL, thread);
    if (!h[0] || !h[1])
        CHECK("sethook", 0, "type=%d error=%lu", type, GetLastError());
}

static void unhook(HHOOK h[2])
{
    if (!UnhookWindowsHookEx(h[0]) || !UnhookWindowsHookEx(h[1]))
        CHECK("unhook", 0, "error=%lu", GetLastError());
}

/* Posts ROUNDS messages to this thread and reads them back. Returns how many were rewritten. */
static int pump(void)
{
    MSG msg;
    int i, changed = 0;

    for (i = 0; i < ROUNDS; i++)
        PostThreadMessageA(GetCurrentThreadId(), WM_TEST, i, TEST_LPARAM);
    for (i = 0; i < ROUNDS; i++) {
        do {
            if (GetMessageA(&msg, NULL, 0, 0) <= 0)
                return -1;
        } while (msg.message != WM_TEST && msg.message != WM_CHANGED);
        changed += msg.message == WM_CHANGED;
    }
    return changed;
}

struct worker { HANDLE ready, go; int changed; };

static DWORD WINAPI worker(void *arg)
{
    struct worker *w = arg;
    MSG msg;

    PeekMessageA(&msg, NULL, 0, 0, PM_NOREMOVE);
    SetEvent(w->ready);
    WaitForSingleObject(w->go, 30000);
    w->changed = pump();
    return 0;
}

int main(void)
{
    WNDCLASSA wc = {0};
    HHOOK h[2];
    MSG msg = {0};
    RECT rect;
    HWND second;
    HANDLE thread;
    struct worker w = {0};
    DWORD id;
    int i, n;

    wc.lpfnWndProc = proc;
    wc.hInstance = GetModuleHandleA(NULL);
    wc.lpszClassName = "hooks32";
    RegisterClassA(&wc);
    window = create();
    CHECK("window", window != NULL, "error=%lu", GetLastError());

    hook(h, WH_GETMESSAGE, getmessage0, getmessage1, GetCurrentThreadId());
    n = pump();
    check_chain("getmessage", ROUNDS);
    CHECK("getmessage-rewrite", n == ROUNDS, "changed=%d want=%d", n, ROUNDS);
    unhook(h);
    n = pump();
    CHECK("unhooked", n == 0 && calls[0] == ROUNDS && calls[1] == ROUNDS,
          "changed=%d newer=%ld older=%ld", n, calls[0], calls[1]);

    hook(h, WH_MSGFILTER, msgfilter0, msgfilter1, GetCurrentThreadId());
    msg.message = WM_TEST;
    msg.lParam = TEST_LPARAM;
    for (i = n = 0; i < ROUNDS; i++)
        n += CallMsgFilterA(&msg, MSGF_USER) != 0;
    check_chain("msgfilter", ROUNDS);
    CHECK("msgfilter-answer", n == ROUNDS, "true=%d want=%d", n, ROUNDS);
    unhook(h);

    hook(h, WH_CALLWNDPROC, callwndproc0, callwndproc1, GetCurrentThreadId());
    for (i = n = 0; i < ROUNDS; i++)
        n += SendMessageA(window, WM_TEST, i, TEST_LPARAM) == TEST_RESULT;
    check_chain("callwndproc", ROUNDS);
    CHECK("callwndproc-result", n == ROUNDS, "right=%d want=%d", n, ROUNDS);
    SetWindowPos(window, NULL, 50, 50, 210, 170, SWP_NOZORDER | SWP_NOACTIVATE);
    CHECK("callwndproc-windowpos", moves[0] == 1 && moves[1] == 1 && !moves_wrong[0] && !moves_wrong[1],
          "newer=%ld older=%ld wrong=%ld/%ld", moves[0], moves[1], moves_wrong[0], moves_wrong[1]);
    CHECK("callwndproc-nccalcsize", calcs[0] && calcs[0] == calcs[1] && !calcs_wrong[0] && !calcs_wrong[1],
          "newer=%ld older=%ld wrong=%ld/%ld", calcs[0], calcs[1], calcs_wrong[0], calcs_wrong[1]);
    unhook(h);

    hook(h, WH_CALLWNDPROCRET, callwndprocret0, callwndprocret1, GetCurrentThreadId());
    for (i = 0; i < ROUNDS; i++)
        SendMessageA(window, WM_TEST, i, TEST_LPARAM);
    check_chain("callwndprocret", ROUNDS);
    unhook(h);

    hook(h, WH_CBT, cbt0, cbt1, GetCurrentThreadId());
    second = create();
    check_chain("cbt-create", 1);
    unhook(h);
    GetWindowRect(second, &rect);
    CHECK("cbt-create-moved", second && rect.left == 60, "window=%p left=%ld want=60", second, rect.left);

    /* A thread of the program hooked by another one, after it started. */
    w.ready = CreateEventA(NULL, FALSE, FALSE, NULL);
    w.go = CreateEventA(NULL, FALSE, FALSE, NULL);
    thread = CreateThread(NULL, 0, worker, &w, 0, &id);
    WaitForSingleObject(w.ready, 30000);
    hook(h, WH_GETMESSAGE, getmessage0, getmessage1, id);
    SetEvent(w.go);
    n = WaitForSingleObject(thread, 60000);
    check_chain("other-thread", ROUNDS);
    CHECK("other-thread-rewrite", n == WAIT_OBJECT_0 && w.changed == ROUNDS, "wait=%d changed=%d", n, w.changed);

    SAY("done %s failures=%d\n", failures ? "FAIL" : "PASS", failures);
    return failures != 0;
}
