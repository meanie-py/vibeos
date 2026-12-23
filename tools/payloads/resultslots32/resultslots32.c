/*
 * resultslots32: win32k writes into a 32-bit program's result slots at the program's width.
 *
 * A 64-bit win32k has 8-byte results. Where a WoW64 thunk passed the program's own pointer
 * through, it wrote 8 bytes into a 4-byte slot. Each check puts guard words right after the
 * slot (or array) and looks at them afterwards.
 *
 * user32 keeps these slots on its own stack, where a program cannot put a guard. So the
 * checks call the syscall stubs inside user32 and imm32 directly; build.sh supplies the
 * service numbers (SVC_*) from win32ss/w32ksvc32.h.
 *
 * Output: "[RESULTSLOTS32] <what> PASS|FAIL ..." lines, then "[RESULTSLOTS32] done PASS|FAIL".
 */
#define _WIN32_WINNT 0x0600
#include <windows.h>
#include <imm.h>

ULONG __cdecl DbgPrint(PCSTR Format, ...);
#define SAY(...) DbgPrint("[RESULTSLOTS32] " __VA_ARGS__)

#define GUARD 0xA5A5A5A5u
#define UNSET 0x5A5A5A5Au

static int failures;
#define CHECK(what, ok, fmt, ...) do { \
        int good_ = (ok); \
        SAY("%s %s " fmt "\n", what, good_ ? "PASS" : "FAIL", __VA_ARGS__); \
        failures += !good_; \
    } while (0)

typedef LRESULT (WINAPI *MESSAGECALL)(HWND, UINT, WPARAM, LPARAM, ULONG_PTR, DWORD, BOOL);
typedef LONG (WINAPI *BUILDHIMCLIST)(DWORD, DWORD, HIMC *, DWORD *);
typedef BOOL (WINAPI *GETFONTFILEINFO)(DWORD, DWORD, void *, SIZE_T, SIZE_T *);

/* The stub "mov eax, number; call [Wow64Transition or its native twin]" in a loaded module. */
static void *find_stub(const char *module, DWORD number)
{
    BYTE *base = (BYTE *)GetModuleHandleA(module);
    IMAGE_NT_HEADERS *nt;
    IMAGE_SECTION_HEADER *s;
    int i;

    if (!base)
        return NULL;
    nt = (IMAGE_NT_HEADERS *)(base + ((IMAGE_DOS_HEADER *)base)->e_lfanew);
    s = IMAGE_FIRST_SECTION(nt);
    for (i = 0; i < nt->FileHeader.NumberOfSections; i++, s++) {
        BYTE *p = base + s->VirtualAddress, *end = p + s->Misc.VirtualSize - 8;
        if (!(s->Characteristics & IMAGE_SCN_MEM_EXECUTE))
            continue;
        for (; p < end; p++)
            if (p[0] == 0xB8 && *(DWORD UNALIGNED *)(p + 1) == number && p[5] == 0xFF && p[6] == 0x15)
                return p;
    }
    return NULL;
}

#define WM_ASK (WM_APP + 1)
#define BROADCAST_DENY 0x424D5144
static UINT broadcast_msg;
#define ANSWER 0x87654321
static struct { int calls; HWND hwnd; UINT msg; ULONG_PTR context; LRESULT result; } async;

static VOID CALLBACK answered(HWND hwnd, UINT msg, ULONG_PTR context, LRESULT result)
{
    async.calls++;
    async.hwnd = hwnd;
    async.msg = msg;
    async.context = context;
    async.result = result;
}

static LRESULT CALLBACK proc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp)
{
    if (msg == broadcast_msg && broadcast_msg)
        return BROADCAST_DENY;
    if (msg == WM_ASK)
        return ANSWER;
    return DefWindowProcA(hwnd, msg, wp, lp);
}

int main(void)
{
    /* win32k's FNID_* for the calls that return an LRESULT through ResultInfo. */
    static const struct { const char *name; DWORD fnid; } calls[] = {
        { "defwindowproc", 0x29E }, { "scrollbar", 0x29A }, { "desktop", 0x29D }, { "menu", 0x29C },
        { "callwndproc", 0x2AB }, { "callwndprocret", 0x2AC }, { "sendmessage", 0x2B1 },
    };
    struct { LRESULT result; DWORD guard[2]; } slot;
    struct { SIZE_T needed; DWORD guard[2]; } font;
    WNDCLASSA wc = {0};
    HWND window;
    MESSAGECALL message_call;
    BUILDHIMCLIST build_himc;
    GETFONTFILEINFO font_info;
    DWORD recipients = BSM_APPLICATIONS, count = 0, i;
    BSMINFO info = { sizeof info };
    HIMC mine[3];
    LONG ret;

    wc.lpfnWndProc = proc;
    wc.hInstance = GetModuleHandleA(NULL);
    wc.lpszClassName = "resultslots32";
    RegisterClassA(&wc);
    window = CreateWindowExA(0, "resultslots32", "resultslots32", WS_OVERLAPPEDWINDOW, 40, 40, 200, 160,
                             NULL, NULL, wc.hInstance, NULL);
    CHECK("window", window != NULL, "error=%lu", GetLastError());

    message_call = (MESSAGECALL)find_stub("user32.dll", SVC_UserMessageCall);
    CHECK("messagecall-stub", message_call != NULL, "stub=%p", message_call);
    for (i = 0; message_call && i < ARRAYSIZE(calls); i++) {
        slot.result = UNSET;
        slot.guard[0] = slot.guard[1] = GUARD;
        message_call(window, WM_NULL, 0, 0, (ULONG_PTR)&slot.result, calls[i].fnid, FALSE);
        CHECK(calls[i].name, slot.guard[0] == GUARD && slot.guard[1] == GUARD && slot.result == 0,
              "result=%lx guard=%08lx,%08lx", slot.result, slot.guard[0], slot.guard[1]);
    }

    /* The refusing window comes back through a struct with two handles in it. */
    broadcast_msg = RegisterWindowMessageA("resultslots32");
    ret = BroadcastSystemMessageExA(BSF_QUERY, &recipients, broadcast_msg, 0, 0, &info);
    CHECK("broadcast", ret == 0 && info.hwnd == window, "ret=%ld hwnd=%p want=%p desktop=%p",
          ret, info.hwnd, window, info.hdesk);

    /* Two pointers go in through that slot, and five words come back through a callback. */
    ret = SendMessageCallbackA(window, WM_ASK, 0, 0, answered, 0x9ABCDEF0);
    CHECK("sendmessagecallback", ret && async.calls == 1 && async.hwnd == window && async.msg == WM_ASK &&
          async.context == 0x9ABCDEF0 && async.result == (LRESULT)ANSWER,
          "ret=%ld calls=%d hwnd=%p msg=%x context=%lx result=%lx", ret, async.calls, async.hwnd, async.msg,
          async.context, async.result);

    font_info = (GETFONTFILEINFO)GetProcAddress(GetModuleHandleA("gdi32.dll"), "GetFontFileInfo");
    font.needed = UNSET;
    font.guard[0] = font.guard[1] = GUARD;
    if (font_info)
        font_info(0x7FFFFFFF, 0, NULL, 0, &font.needed);    /* no such font: needs 0 */
    CHECK("fontfileinfo", font_info && !font.needed && font.guard[0] == GUARD && font.guard[1] == GUARD,
          "needed=%lx guard=%08lx,%08lx", font.needed, font.guard[0], font.guard[1]);

    for (i = 0; i < ARRAYSIZE(mine); i++)
        mine[i] = ImmCreateContext();
    build_himc = (BUILDHIMCLIST)find_stub("imm32.dll", SVC_UserBuildHimcList);
    CHECK("himclist-stub", build_himc != NULL, "stub=%p", build_himc);
    if (build_himc && !mine[0])
        SAY("himclist SKIP no input contexts on this system\n");
    else if (build_himc) {
        HIMC list[64 + 64];
        DWORD found = 0, touched = 0, j;

        for (i = 0; i < ARRAYSIZE(list); i++)
            list[i] = (HIMC)GUARD;
        ret = build_himc(GetCurrentThreadId(), 64, list, &count);
        for (i = 0; i < count && i < 64; i++)
            for (j = 0; j < ARRAYSIZE(mine); j++)
                found += list[i] == mine[j];
        for (i = count; i < ARRAYSIZE(list); i++)
            touched += list[i] != (HIMC)GUARD;
        CHECK("himclist", ret == 0 && found == ARRAYSIZE(mine) && !touched,
              "status=%lx count=%lu mine=%lu overrun=%lu", ret, count, found, touched);
    }

    SAY("done %s failures=%d\n", failures ? "FAIL" : "PASS", failures);
    return failures != 0;
}
