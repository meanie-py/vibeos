/* GetAsyncKeyState after every key pressed and released by a program: the wanted keys are down, no others.
 * keybd_event, SendInput and, for the mouse buttons, mouse_event. Passes on Windows 11 (payload.yaml). */
#include <windows.h>
#include <stdio.h>
#include <string.h>

ULONG __cdecl DbgPrint(const char *, ...);

#define TAG "[KEYSTATE] "

static int failures, checks;
static HWND window;

static void say(const char *text)
{
    printf(TAG "%s\n", text);
    fflush(stdout);
    DbgPrint(TAG "%s\n", text);
}

/* It keeps every key and click to itself, so none of them starts something. And it keeps its keyboard
 * layout: at start-up kbswitch asks every window to change to the one of its icon. */
static LRESULT CALLBACK proc(HWND window, UINT message, WPARAM w, LPARAM l)
{
    if ((message >= WM_KEYFIRST && message <= WM_KEYLAST) || (message >= WM_MOUSEFIRST && message <= WM_MOUSELAST)
        || message == WM_APPCOMMAND || message == WM_SYSCOMMAND || message == WM_CONTEXTMENU || message == WM_HELP
        || message == WM_INPUTLANGCHANGEREQUEST)
        return 0;
    return DefWindowProcA(window, message, w, l);
}

static void pump(void)
{
    MSG message;

    while (PeekMessageA(&message, NULL, 0, 0, PM_REMOVE))
        DispatchMessageA(&message);
}

/* Keys go by the keyboard layout of the window in front, and some of the keys bring another one there: the
 * Windows key does it with the taskbar. */
static void to_front(void)
{
    int tries;

    for (tries = 0; tries < 30 && GetForegroundWindow() != window; tries++)
    {
        SetForegroundWindow(window);
        pump();
        if (GetForegroundWindow() != window)
            Sleep(10);
    }
}

static int is_down(int key)
{
    return (GetAsyncKeyState(key) & 0x8000) != 0;
}

/* Shift, Ctrl and Alt: the generic key goes with the left and the right one, and stands for the left one. */
static int wanted(int pressed, int key)
{
    static const BYTE sides[][3] = { { VK_SHIFT, VK_LSHIFT, VK_RSHIFT }, { VK_CONTROL, VK_LCONTROL, VK_RCONTROL },
                                     { VK_MENU, VK_LMENU, VK_RMENU } };
    int i;

    for (i = 0; i < 3; i++)
        if (pressed == sides[i][0] || pressed == sides[i][1] || pressed == sides[i][2])
            return key == sides[i][0] || key == (pressed == sides[i][0] ? sides[i][1] : pressed);
    return key == pressed;
}

static int altgr; /* also wanted: the left Ctrl that comes with AltGr */

/* `pressed`: 0 after the release. */
static void check(const char *how, int event, int pressed)
{
    char text[600];
    int key, tries, wrong = 1, used;

    for (tries = 0; wrong && tries < 30; tries++)
    {
        pump();
        for (wrong = 0, key = 1; key < 255; key++)
            wrong += is_down(key) != ((pressed && wanted(pressed, key)) || (altgr && wanted(VK_LCONTROL, key)));
        if (wrong)
            Sleep(10);
    }
    checks++;
    if (!wrong)
        return;
    failures++;
    if (GetForegroundWindow() != window)
    {
        HWND front = GetForegroundWindow();
        char name[60] = "";

        GetClassNameA(front, name, sizeof name);
        sprintf(text, "%s 0x%02x %s: the next line is no answer about the key: a %s window took the front, layout %p",
                how, event, pressed ? "pressed" : "released", name, GetKeyboardLayout(GetWindowThreadProcessId(front, NULL)));
        say(text);
    }
    used = sprintf(text, "%s 0x%02x %s: FAIL, down are", how, event, pressed ? "pressed" : "released");
    for (key = 1; key < 255 && used < 560; key++)
        if (is_down(key))
            used += sprintf(text + used, " %02x", key);
    say(text);
}

static void send_key(int key, int scan, DWORD flags)
{
    INPUT input = { INPUT_KEYBOARD };

    input.ki.wVk = (WORD)key;
    input.ki.wScan = (WORD)scan;
    input.ki.dwFlags = flags;
    SendInput(1, &input, sizeof input);
}

/* Windows 11 takes a moment before keys go by a new layout: right Alt says which one it is. */
static int wait_layout(HKL layout, int has_altgr)
{
    char text[160];
    int i, found = !has_altgr;

    for (i = 0; i < 30 && (GetKeyboardLayout(0) != layout || found != has_altgr || !i); i++)
    {
        Sleep(100);
        SetForegroundWindow(window); /* keys go by the layout of the window in front */
        pump();
        send_key(VK_RMENU, 0, 0);
        pump();
        found = is_down(VK_LCONTROL);
        send_key(VK_RMENU, 0, KEYEVENTF_KEYUP);
    }
    checks++;
    if (GetKeyboardLayout(0) == layout && found == has_altgr)
        return 1;
    failures++;
    sprintf(text, "%s layout: FAIL, not in effect: wanted %p, have %p, left Ctrl with right Alt %d, window in front %d",
            has_altgr ? "German" : "first", layout, GetKeyboardLayout(0), found, GetForegroundWindow() == window);
    say(text);
    return 0;
}

/* AltGr: on a layout that has it, right Alt brings left Ctrl with it, and takes it along. */
static void check_altgr(void)
{
    static const struct { BYTE key, scan; DWORD flags; } forms[] = {
        { VK_RMENU, 0, 0 }, { VK_RMENU, 0x38, KEYEVENTF_EXTENDEDKEY }, { 0, 0x38, KEYEVENTF_SCANCODE | KEYEVENTF_EXTENDEDKEY },
    };
    HKL before = GetKeyboardLayout(0);
    int i;

    if (wait_layout(LoadKeyboardLayoutA("00000407", KLF_ACTIVATE), 1))
    {
        for (i = 0; i < 3; i++)
        {
            send_key(forms[i].key, forms[i].scan, forms[i].flags);
            altgr = 1;
            check("AltGr form", i, VK_RMENU);
            send_key('Q', 0, 0);
            send_key('Q', 0, KEYEVENTF_KEYUP);
            check("AltGr+Q form", i, VK_RMENU);
            send_key(forms[i].key, forms[i].scan, forms[i].flags | KEYEVENTF_KEYUP);
            altgr = 0;
            check("AltGr form", i, 0);
        }
        send_key(VK_LMENU, 0, 0);
        check("left Alt, German", VK_LMENU, VK_LMENU);
        send_key(VK_LMENU, 0, KEYEVENTF_KEYUP);
        check("left Alt, German", VK_LMENU, 0);
    }
    ActivateKeyboardLayout(before, 0);
    wait_layout(before, 0);
}

int main(void)
{
    static const struct { DWORD down, up, data; int key; } buttons[] = {
        { MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, 0, VK_LBUTTON },
        { MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, 0, VK_RBUTTON },
        { MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, 0, VK_MBUTTON },
        { MOUSEEVENTF_XDOWN, MOUSEEVENTF_XUP, XBUTTON1, VK_XBUTTON1 },
        { MOUSEEVENTF_XDOWN, MOUSEEVENTF_XUP, XBUTTON2, VK_XBUTTON2 },
    };
    /* Which side a Shift, Ctrl or Alt event is for: `side` is what Windows 11 says is down. */
    static const struct { BYTE key, scan; DWORD flags; int side; } sides[] = {
        { VK_SHIFT, 0x2A, 0, VK_LSHIFT }, { VK_SHIFT, 0x36, 0, VK_RSHIFT }, { VK_SHIFT, 0, KEYEVENTF_EXTENDEDKEY, VK_LSHIFT },
        { VK_LSHIFT, 0x36, KEYEVENTF_EXTENDEDKEY, VK_LSHIFT }, { VK_RSHIFT, 0x2A, 0, VK_RSHIFT },
        { VK_CONTROL, 0x1D, 0, VK_LCONTROL }, { VK_CONTROL, 0x1D, KEYEVENTF_EXTENDEDKEY, VK_RCONTROL },
        { VK_LCONTROL, 0x1D, KEYEVENTF_EXTENDEDKEY, VK_LCONTROL }, { VK_RCONTROL, 0x1D, 0, VK_RCONTROL },
        { VK_MENU, 0x38, 0, VK_LMENU }, { VK_MENU, 0x38, KEYEVENTF_EXTENDEDKEY, VK_RMENU },
        { VK_LMENU, 0x38, KEYEVENTF_EXTENDEDKEY, VK_LMENU }, { VK_RMENU, 0x38, 0, VK_RMENU },
        { 0, 0x2A, KEYEVENTF_SCANCODE, VK_LSHIFT }, { 0, 0x36, KEYEVENTF_SCANCODE, VK_RSHIFT },
        { 0, 0x1D, KEYEVENTF_SCANCODE, VK_LCONTROL }, { 0, 0x1D, KEYEVENTF_SCANCODE | KEYEVENTF_EXTENDEDKEY, VK_RCONTROL },
        { 0, 0x38, KEYEVENTF_SCANCODE, VK_LMENU }, { 0, 0x38, KEYEVENTF_SCANCODE | KEYEVENTF_EXTENDEDKEY, VK_RMENU },
    };
    WNDCLASSA class = { 0 };
    char text[80];
    int key, i;

    class.lpfnWndProc = proc;
    class.hInstance = GetModuleHandleA(NULL);
    class.lpszClassName = "keystate";
    RegisterClassA(&class);
    window = CreateWindowExA(WS_EX_TOPMOST, "keystate", "keystate", WS_POPUP | WS_VISIBLE, 100, 100, 300, 200,
                             NULL, NULL, class.hInstance, NULL);
    SetForegroundWindow(window);
    SetCursorPos(250, 200);
    pump();
    say("start");
    check("nothing", 0, 0);
    check_altgr(); /* first: some of the keys below open other windows on Windows */
    for (key = 1; key < 255; key++)
    {
        /* Sleep would put the machine to sleep. 0xE4, the "00" key, counts as 0x30 on Windows. */
        if (key == VK_SLEEP || key == 0xE4)
            continue;
        to_front();
        keybd_event((BYTE)key, 0, 0, 0);
        check("keybd_event", key, key);
        keybd_event((BYTE)key, 0, KEYEVENTF_KEYUP, 0);
        check("keybd_event", key, 0);
        to_front();
        send_key(key, 0, 0);
        check("SendInput", key, key);
        send_key(key, 0, KEYEVENTF_KEYUP);
        check("SendInput", key, 0);
    }
    for (i = 0; i < (int)(sizeof sides / sizeof *sides); i++)
    {
        to_front();
        send_key(sides[i].key, sides[i].scan, sides[i].flags);
        sprintf(text, "side row %d", i);
        check(text, sides[i].side, sides[i].side);
        send_key(sides[i].key, sides[i].scan, sides[i].flags | KEYEVENTF_KEYUP);
        check(text, sides[i].side, 0);
    }
    /* Both sides down, one goes up: the other one still is, and so is the plain key. */
    for (key = VK_LSHIFT; key <= VK_RMENU; key += 2)
    {
        for (i = 0; i < 2; i++)
        {
            to_front();
            send_key(key, 0, 0);
            send_key(key + 1, 0, 0);
            send_key(key + i, 0, KEYEVENTF_KEYUP);
            check("both sides, up", key + i, key + 1 - i);
            send_key(key + 1 - i, 0, KEYEVENTF_KEYUP);
            check("both sides, up", key + 1 - i, 0);
        }
    }
    for (i = 0; i < 5; i++)
    {
        SetForegroundWindow(window);
        SetCursorPos(250, 200);
        mouse_event(buttons[i].down, 0, 0, buttons[i].data, 0);
        check("mouse_event", buttons[i].key, buttons[i].key);
        mouse_event(buttons[i].up, 0, 0, buttons[i].data, 0);
        check("mouse_event", buttons[i].key, 0);
    }
    sprintf(text, "done VERDICT=%s checks=%d failures=%d", failures ? "FAIL" : "PASS", checks, failures);
    say(text);
    return failures != 0;
}
