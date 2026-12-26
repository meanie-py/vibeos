/* The icons beside the clock, read from the running Explorer: whether the volume icon is there,
 * and whether every icon that isn't hidden lies inside the notification area. */
#include <stdio.h>
#include <windows.h>
#include <commctrl.h>
#include <mmsystem.h>
#include <shellapi.h>

#define WAIT_MS 30000

static HANDLE process;
static BYTE *remote;

/* Sends a toolbar message whose answer goes to a buffer in Explorer, and fetches that. */
static BOOL ask(HWND toolbar, UINT message, WPARAM index, void *answer, SIZE_T size)
{
    SIZE_T done;

    return SendMessageW(toolbar, message, index, (LPARAM)remote) &&
           ReadProcessMemory(process, remote, answer, size, &done) && done == size;
}

/* Counts the icons and those outside the area; gives 1 if the volume icon is among the visible. */
static int look(HWND area, HWND toolbar, int *icons, int *outside, BOOL print)
{
    int count = (int)SendMessageW(toolbar, TB_BUTTONCOUNT, 0, 0), i, volume = 0;
    RECT bounds, r;

    *icons = *outside = 0;
    GetWindowRect(area, &bounds);
    for (i = 0; i < count; i++)
    {
        /* Explorer keeps the icon's NOTIFYICONDATAW behind its button. */
        NOTIFYICONDATAW data;
        TBBUTTON button;
        SIZE_T done;
        BOOL inside;

        if (!ask(toolbar, TB_GETBUTTON, i, &button, sizeof(button)) || (button.fsState & TBSTATE_HIDDEN))
            continue;
        if (!ask(toolbar, TB_GETITEMRECT, i, &r, sizeof(r)) ||
            !ReadProcessMemory(process, (void *)button.dwData, &data, sizeof(data), &done))
            continue;
        MapWindowPoints(toolbar, NULL, (POINT *)&r, 2);
        /* A button is taller than the area; its picture is a small icon near the top. */
        inside = r.left >= bounds.left && r.right <= bounds.right && r.top >= bounds.top &&
                 r.top + GetSystemMetrics(SM_CYSMICON) <= bounds.bottom && r.right > r.left;
        data.szTip[ARRAYSIZE(data.szTip) - 1] = 0;
        ++*icons;
        *outside += !inside;
        volume |= inside && data.hIcon && !wcsncmp(data.szTip, L"Volume", 6);
        if (print)
            printf("# icon '%ls' at %ld,%ld-%ld,%ld, area %ld,%ld-%ld,%ld\n", data.szTip, r.left, r.top,
                   r.right, r.bottom, bounds.left, bounds.top, bounds.right, bounds.bottom);
    }
    return volume;
}

int main(void)
{
    DWORD start = GetTickCount(), pid = 0;
    int volume = 0, icons = 0, outside = 0;
    HWND area = NULL, toolbar = NULL;

    setvbuf(stdout, NULL, _IONBF, 0);
    printf("sound card: %s\n", waveOutGetNumDevs() ? "present" : "missing");
    /* The icons come one by one after the taskbar. */
    for (;;)
    {
        area = FindWindowExW(FindWindowW(L"Shell_TrayWnd", NULL), NULL, L"TrayNotifyWnd", NULL);
        toolbar = FindWindowExW(FindWindowExW(area, NULL, L"SysPager", NULL), NULL, L"ToolbarWindow32", NULL);
        if (toolbar && !process)
        {
            GetWindowThreadProcessId(toolbar, &pid);
            process = OpenProcess(PROCESS_VM_OPERATION | PROCESS_VM_READ | PROCESS_VM_WRITE, FALSE, pid);
            remote = VirtualAllocEx(process, NULL, 4096, MEM_COMMIT, PAGE_READWRITE);
        }
        if (remote && (volume = look(area, toolbar, &icons, &outside, FALSE)) && !outside)
            break;
        if (GetTickCount() - start > WAIT_MS)
            break;
        Sleep(250);
    }
    printf("notification area: %s\n", remote ? "found" : "missing");
    if (remote)
        volume = look(area, toolbar, &icons, &outside, TRUE);
    printf("volume icon: %s\n", volume ? "visible" : "missing");
    printf("icons outside: %d\n", outside);
    puts("probe done");
    return 0;
}
