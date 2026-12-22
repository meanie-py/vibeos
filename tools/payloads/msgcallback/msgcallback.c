/*
 * msgcallback: SendMessageCallback hands the window's answer to the callback unchanged.
 *
 * Every answer is sent twice, because win32k has two paths: to a window of the calling thread
 * (called at once) and to a window of another thread (the answer comes back through the queue).
 *
 * Output: "[MSGCALLBACK] <window> <answer> PASS|FAIL ..." lines, then "[MSGCALLBACK] done PASS|FAIL".
 */
#define _WIN32_WINNT 0x0600
#include <windows.h>

ULONG __cdecl DbgPrint(PCSTR Format, ...);
#define SAY(...) DbgPrint("[MSGCALLBACK] " __VA_ARGS__)

#define WM_ASK (WM_APP + 1)     /* wParam is the answer to give */
#define CONTEXT ((ULONG_PTR)0x1234)

static struct { int calls; HWND hwnd; UINT msg; ULONG_PTR context; LRESULT result; } got;
static HWND other;
static HANDLE ready;

static LRESULT CALLBACK proc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp)
{
    return msg == WM_ASK ? (LRESULT)wp : DefWindowProcA(hwnd, msg, wp, lp);
}

static VOID CALLBACK answered(HWND hwnd, UINT msg, ULONG_PTR context, LRESULT result)
{
    got.calls++;
    got.hwnd = hwnd;
    got.msg = msg;
    got.context = context;
    got.result = result;
}

static HWND make_window(void)
{
    return CreateWindowExA(0, "msgcallback", "msgcallback", WS_OVERLAPPEDWINDOW, 40, 40, 200, 160,
                           NULL, NULL, GetModuleHandleA(NULL), NULL);
}

static DWORD WINAPI other_thread(void *unused)
{
    MSG msg;

    other = make_window();
    SetEvent(ready);
    while (GetMessageA(&msg, NULL, 0, 0) > 0)
        DispatchMessageA(&msg);
    return 0;
}

static int check(const char *where, HWND window, const char *name, LRESULT answer)
{
    MSG msg;
    int good, tries;
    BOOL sent;

    ZeroMemory(&got, sizeof got);
    SAY("%s %s sending\n", where, name);
    sent = SendMessageCallbackA(window, WM_ASK, (WPARAM)answer, 0, answered, CONTEXT);
    /* An answer from another thread arrives while this one looks at its messages. */
    for (tries = 0; sent && !got.calls && tries < 100; tries++) {
        while (PeekMessageA(&msg, NULL, 0, 0, PM_REMOVE))
            DispatchMessageA(&msg);
        if (!got.calls)
            Sleep(50);
    }
    good = sent && got.calls == 1 && got.hwnd == window && got.msg == WM_ASK && got.context == CONTEXT &&
           got.result == answer;
    SAY("%s %s %s sent=%d calls=%d msg=%x context=%p result=%p want=%p\n", where, name, good ? "PASS" : "FAIL",
        sent, got.calls, got.msg, (void *)got.context, (void *)got.result, (void *)answer);
    return !good;
}

int main(void)
{
    static const struct { const char *name; LRESULT value; } answers[] = {
        { "zero", 0 },
        { "positive", 0x1234567 },
        { "minus-one", -1 },
        { "lowest", (LRESULT)((ULONG_PTR)1 << (sizeof(ULONG_PTR) * 8 - 1)) },
    };
    WNDCLASSA wc = {0};
    HWND own;
    int failures = 0;
    unsigned i;

    wc.lpfnWndProc = proc;
    wc.hInstance = GetModuleHandleA(NULL);
    wc.lpszClassName = "msgcallback";
    RegisterClassA(&wc);
    ready = CreateEventA(NULL, FALSE, FALSE, NULL);
    CloseHandle(CreateThread(NULL, 0, other_thread, NULL, 0, NULL));
    WaitForSingleObject(ready, INFINITE);
    own = make_window();
    if (!own || !other) {
        SAY("done FAIL no window\n");
        return 1;
    }
    for (i = 0; i < ARRAYSIZE(answers); i++) {
        failures += check("other-thread", other, answers[i].name, answers[i].value);
        failures += check("own-thread", own, answers[i].name, answers[i].value);
    }
    SAY("done %s failures=%d\n", failures ? "FAIL" : "PASS", failures);
    return failures != 0;
}
