/* GetAsyncKeyState after every key pressed and released by a program: the wanted keys are down, no others.
 * keybd_event, SendInput and, for the mouse buttons, mouse_event. Passes on Windows 11 (payload.yaml). */
#include <windows.h>
#include <stdio.h>
#include <string.h>

ULONG __cdecl DbgPrint(const char *, ...);

#define TAG "[KEYSTATE] "

static int failures, checks;

static void say(const char *text)
{
    printf(TAG "%s\n", text);
    fflush(stdout);
    DbgPrint(TAG "%s\n", text);
}

/* It keeps every key and click to itself, so none of them starts something. */
static LRESULT CALLBACK proc(HWND window, UINT message, WPARAM w, LPARAM l)
{
    if ((message >= WM_KEYFIRST && message <= WM_KEYLAST) || (message >= WM_MOUSEFIRST && message <= WM_MOUSELAST)
        || message == WM_APPCOMMAND || message == WM_SYSCOMMAND || message == WM_CONTEXTMENU || message == WM_HELP)
        return 0;
    return DefWindowProcA(window, message, w, l);
}

static void pump(void)
{
    MSG message;

    while (PeekMessageA(&message, NULL, 0, 0, PM_REMOVE))
        DispatchMessageA(&message);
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

/* `pressed`: 0 after the release. */
static void check(const char *how, int event, int pressed)
{
    char text[600];
    int key, tries, wrong = 1, used;

    for (tries = 0; wrong && tries < 30; tries++)
    {
        pump();
        for (wrong = 0, key = 1; key < 255; key++)
            wrong += is_down(key) != (pressed && wanted(pressed, key));
        if (wrong)
            Sleep(10);
    }
    checks++;
    if (!wrong)
        return;
    failures++;
    used = sprintf(text, "%s 0x%02x %s: FAIL, down are", how, event, pressed ? "pressed" : "released");
    for (key = 1; key < 255 && used < 560; key++)
        if (is_down(key))
            used += sprintf(text + used, " %02x", key);
    say(text);
}

static void send_key(int key, DWORD flags)
{
    INPUT input = { INPUT_KEYBOARD };

    input.ki.wVk = (WORD)key;
    input.ki.dwFlags = flags;
    SendInput(1, &input, sizeof input);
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
    WNDCLASSA class = { 0 };
    HWND window;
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
    for (key = 1; key < 255; key++)
    {
        /* Sleep would put the machine to sleep. 0xE4, the "00" key, counts as 0x30 on Windows. */
        if (key == VK_SLEEP || key == 0xE4)
            continue;
        keybd_event((BYTE)key, 0, 0, 0);
        check("keybd_event", key, key);
        keybd_event((BYTE)key, 0, KEYEVENTF_KEYUP, 0);
        check("keybd_event", key, 0);
        send_key(key, 0);
        check("SendInput", key, key);
        send_key(key, KEYEVENTF_KEYUP);
        check("SendInput", key, 0);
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
