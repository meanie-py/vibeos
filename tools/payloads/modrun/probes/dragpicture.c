/* The picture under the mouse that shell32's DAD_* functions show while something is dragged.
 * The first lines drag the same image list with comctl32 alone: what must be seen on the screen. */
#include <stdio.h>
#include <windows.h>
#include <commctrl.h>

#define SIDE 200

static HWND window;

/* Where the white window isn't white on the screen. */
static const char *seen(void)
{
    static DWORD pixels[SIDE * SIDE];
    static char text[64];
    BITMAPINFO info = {{sizeof(info.bmiHeader), SIDE, -SIDE, 1, 32}};
    HDC screen = GetDC(NULL), memory = CreateCompatibleDC(screen);
    DWORD start = GetTickCount();
    int i, left = SIDE, top = SIDE, right = 0, bottom = 0;
    void *bits;
    HBITMAP bitmap;
    HGDIOBJ old;
    MSG msg;

    while (GetTickCount() - start < 150)
    {
        while (PeekMessageW(&msg, NULL, 0, 0, PM_REMOVE))
            DispatchMessageW(&msg);
        Sleep(10);
    }
    bitmap = CreateDIBSection(memory, &info, DIB_RGB_COLORS, &bits, NULL, 0);
    old = SelectObject(memory, bitmap);
    BitBlt(memory, 0, 0, SIDE, SIDE, screen, 50, 50, SRCCOPY | CAPTUREBLT);
    GdiFlush();
    memcpy(pixels, bits, sizeof(pixels));
    SelectObject(memory, old);
    DeleteObject(bitmap);
    DeleteDC(memory);
    ReleaseDC(NULL, screen);

    for (i = 0; i < SIDE * SIDE; i++)
    {
        if ((pixels[i] & 0xffffff) == 0xffffff)
            continue;
        left = min(left, i % SIDE);
        right = max(right, i % SIDE + 1);
        top = min(top, i / SIDE);
        bottom = max(bottom, i / SIDE + 1);
    }
    if (!right)
        return "nothing";
    sprintf(text, "%d,%d-%d,%d", left, top, right, bottom);
    return text;
}

#define SAY(name, call) do { int result = (call); printf(name ": %d, %s\n", result, seen()); } while (0)

int main(void)
{
    HMODULE shell32 = LoadLibraryW(L"shell32.dll");
    BOOL (WINAPI *enter)(HWND, POINT) = (void *)GetProcAddress(shell32, (LPCSTR)131);
    BOOL (WINAPI *leave)(void) = (void *)GetProcAddress(shell32, (LPCSTR)132);
    BOOL (WINAPI *move)(POINT) = (void *)GetProcAddress(shell32, (LPCSTR)134);
    BOOL (WINAPI *set)(HIMAGELIST, POINT *) = (void *)GetProcAddress(shell32, (LPCSTR)136);
    BOOL (WINAPI *show)(BOOL) = (void *)GetProcAddress(shell32, (LPCSTR)137);
    POINT here = {40, 40}, there = {90, 40}, hotspot = {4, 4};
    RECT all = {0, 0, 32, 32};
    HIMAGELIST images;
    HBITMAP bitmap;
    HGDIOBJ old;
    HDC screen, memory;

    setvbuf(stdout, NULL, _IONBF, 0);
    if (!enter || !leave || !move || !set || !show)
    {
        printf("exports missing\n");
        return 1;
    }
    InitCommonControls();
    window = CreateWindowExW(WS_EX_TOPMOST, L"static", L"", WS_POPUP | WS_VISIBLE | SS_WHITERECT, 50, 50, SIDE,
                             SIDE, NULL, NULL, NULL, NULL);
    UpdateWindow(window);

    screen = GetDC(NULL);
    memory = CreateCompatibleDC(screen);
    bitmap = CreateCompatibleBitmap(screen, 32, 32);
    old = SelectObject(memory, bitmap);
    FillRect(memory, &all, GetStockObject(BLACK_BRUSH));
    SelectObject(memory, old);
    images = ImageList_Create(32, 32, ILC_COLOR24, 1, 1);
    ImageList_Add(images, bitmap, NULL);
    printf("window: %s\n", seen());

    ImageList_BeginDrag(images, 0, hotspot.x, hotspot.y);
    SAY("comctl32 enter", ImageList_DragEnter(window, here.x, here.y));
    SAY("comctl32 move", ImageList_DragMove(there.x, there.y));
    SAY("comctl32 leave", ImageList_DragLeave(window));
    ImageList_EndDrag();

    SAY("enter without a picture", enter(window, here));
    SAY("move before enter", move(here));
    SAY("set", set(images, &hotspot));
    SAY("enter", enter(window, here));
    SAY("move", move(there));
    SAY("hide", show(FALSE));
    SAY("show", show(TRUE));
    SAY("leave", leave());
    SAY("second leave", leave());
    SAY("set without a hotspot", set(images, NULL));
    SAY("enter again", enter(window, here));
    SAY("clear", set((HIMAGELIST)(LONG_PTR)-1, NULL));
    SAY("enter after clear", enter(window, here));
    printf("probe done\n");
    return 0;
}
