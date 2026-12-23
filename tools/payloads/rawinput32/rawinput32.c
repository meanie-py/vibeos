/*
 * rawinput32: a 32-bit program gets raw mouse input from the machine's own mouse.
 *
 * It registers for raw mouse input, asks the host to move the mouse ("[RAWINPUT32] ready",
 * payload.yaml drive_on), and checks what WM_INPUT brings: the packet sizes, the device handle
 * against the device list, and the sum of the movement, which must be exactly what the host
 * sent. Injected input would not do: win32k makes WM_INPUT only from device packets.
 *
 * Output: "[RAWINPUT32] <what> PASS|FAIL ..." lines, then "[RAWINPUT32] done PASS|FAIL".
 */
#define _WIN32_WINNT 0x0600
#include <windows.h>
#include <stdio.h>

ULONG __cdecl DbgPrint(PCSTR Format, ...);
#define SAY(...) DbgPrint("[RAWINPUT32] " __VA_ARGS__)

/* The movement payload.yaml's drive_on steps add up to. */
#define WANT_X 70
#define WANT_Y (-30)

static int failures;
#define CHECK(what, ok, fmt, ...) do { \
        int good_ = (ok); \
        SAY("%s %s " fmt "\n", what, good_ ? "PASS" : "FAIL", __VA_ARGS__); \
        failures += !good_; \
    } while (0)

static RAWINPUTDEVICELIST devices[16];
static UINT device_count;
static LONG sum_x, sum_y;
static UINT packets, bad_size, bad_device, unread, downs, ups;

static void on_input(HRAWINPUT handle)
{
    RAWINPUT raw;
    UINT need = 0, size = sizeof raw, i;

    packets++;
    if (GetRawInputData(handle, RID_INPUT, NULL, &need, sizeof(RAWINPUTHEADER)) != 0
        || GetRawInputData(handle, RID_INPUT, &raw, &size, sizeof(RAWINPUTHEADER)) == (UINT)-1) {
        if (!unread++)
            SAY("first unreadable packet: handle=%p error=%lu\n", handle, GetLastError());
        return;
    }
    if (need != sizeof(RAWINPUTHEADER) + sizeof(RAWMOUSE) || raw.header.dwSize != need) {
        if (!bad_size++)
            SAY("first wrong size: needed=%u header=%lu\n", need, raw.header.dwSize);
    }
    for (i = 0; i < device_count; i++)
        if (devices[i].hDevice == raw.header.hDevice && devices[i].dwType == RIM_TYPEMOUSE)
            break;
    if (i == device_count && !bad_device++)
        SAY("first unknown device: %p\n", raw.header.hDevice);
    sum_x += raw.data.mouse.lLastX;
    sum_y += raw.data.mouse.lLastY;
    downs += (raw.data.mouse.usButtonFlags & RI_MOUSE_LEFT_BUTTON_DOWN) != 0;
    ups += (raw.data.mouse.usButtonFlags & RI_MOUSE_LEFT_BUTTON_UP) != 0;
}

static LRESULT CALLBACK proc(HWND hwnd, UINT msg, WPARAM wparam, LPARAM lparam)
{
    if (msg == WM_INPUT)
        on_input((HRAWINPUT)lparam);
    return DefWindowProcA(hwnd, msg, wparam, lparam);
}

int main(void)
{
    WNDCLASSA wc = {0};
    RAWINPUTDEVICE want = { 1, 2, RIDEV_INPUTSINK, NULL }, got[2] = {{0}};
    MOUSEMOVEPOINT at = {0}, history[64];
    UINT n = 2, i, named = 0;
    POINT cursor;
    DWORD t0;
    MSG msg;
    int points;

    wc.lpfnWndProc = proc;
    wc.lpszClassName = "rawinput32";
    RegisterClassA(&wc);
    want.hwndTarget = CreateWindowA("rawinput32", "rawinput32", WS_POPUP, 0, 0, 10, 10, NULL, NULL, NULL, NULL);

    CHECK("register", RegisterRawInputDevices(&want, 1, sizeof want), "error=%lu", GetLastError());
    i = GetRegisteredRawInputDevices(got, &n, sizeof got[0]);
    CHECK("registered", i == 1 && got[0].usUsage == 2 && got[0].dwFlags == want.dwFlags && got[0].hwndTarget == want.hwndTarget,
          "count=%d usage=%u flags=%lx target=%p want=%p", (int)i, got[0].usUsage, got[0].dwFlags, got[0].hwndTarget, want.hwndTarget);

    n = 16;
    device_count = GetRawInputDeviceList(devices, &n, sizeof devices[0]);
    if (device_count == (UINT)-1)
        device_count = 0;
    for (i = 0; i < device_count; i++) {
        WCHAR name[128];
        RID_DEVICE_INFO info = { sizeof info };
        UINT cch = 128, cb = sizeof info;
        if ((int)GetRawInputDeviceInfoW(devices[i].hDevice, RIDI_DEVICENAME, name, &cch) > 0
            && GetRawInputDeviceInfoW(devices[i].hDevice, RIDI_DEVICEINFO, &info, &cb) == sizeof info
            && info.dwType == devices[i].dwType)
            named++;
    }
    CHECK("devices", device_count > 0 && named == device_count, "listed=%u answered=%u", device_count, named);

    SAY("ready\n");
    for (t0 = GetTickCount(); !ups && GetTickCount() - t0 < 90000;) {
        MsgWaitForMultipleObjects(0, NULL, FALSE, 1000, QS_ALLINPUT);
        while (PeekMessageA(&msg, NULL, 0, 0, PM_REMOVE))
            DispatchMessageA(&msg);
    }
    CHECK("packets", packets && !unread && !bad_size && !bad_device,
          "count=%u unread=%u wrong-size=%u unknown-device=%u", packets, unread, bad_size, bad_device);
    CHECK("movement", sum_x == WANT_X && sum_y == WANT_Y, "x=%ld y=%ld want %d %d", sum_x, sum_y, WANT_X, WANT_Y);
    CHECK("click", downs == 1 && ups == 1, "down=%u up=%u", downs, ups);

    GetCursorPos(&cursor);
    at.x = cursor.x;
    at.y = cursor.y;
    memset(history, 0xAA, sizeof history);
    SetLastError(0);
    points = GetMouseMovePointsEx(sizeof at, &at, history, 64, GMMP_USE_DISPLAY_POINTS);
    CHECK("history", points > 1 && history[0].x == cursor.x && history[0].y == cursor.y && history[points - 1].time != 0xAAAAAAAA,
          "points=%d newest=%d,%d cursor=%ld,%ld error=%lu", points, history[0].x, history[0].y, cursor.x, cursor.y, GetLastError());

    SAY("done %s\n", failures ? "FAIL" : "PASS");
    return failures;
}
