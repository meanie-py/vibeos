/* dcwidth - a handle must mean the same object however its 32 bits are widened.
 *
 * The top bits of a GDI or USER handle count how often its slot was used. Once that sets bit 31,
 * WoW64 passes a 32-bit program's handle sign-extended (0xFFFFFFFF8xxxxxxx). When win32k kept its own
 * copy zero-extended, code that compares all 64 bits missed it: WindowFromDC found no window and
 * ReleaseDC failed for a window's own DC or its class's, whenever the DC happened to get such a slot.
 *
 * GDI handles are now sign-extended where they are made, as on Windows 11, and USER handles never
 * reach bit 31. So every handle must equal its own low 32 bits sign-extended. Only a 64-bit program
 * can see that, and only a 32-bit one goes through WoW64: the 64-bit build runs first, then starts
 * the 32-bit one.
 *
 * Each case makes and destroys its object until the count has gone far enough, so nothing depends
 * on luck. A case that never gets there fails.
 */
#include <windows.h>

ULONG __cdecl DbgPrint(PCSTR Format, ...);

#define ENOUGH 3     /* handles of each kind to check */
#define ROUNDS 20000 /* a slot is free again after each round, and its count wraps at 256 */
#define USER_ROUNDS 200000 /* the same for USER slots, whose count wraps at 0x8000 */

#ifdef _WIN64
#define BITS "64-bit"
#else
#define BITS "32-bit"
#endif

struct tally { int low, high, failed; };

static int more(const struct tally *t, int round)
{
    return round < ROUNDS && (t->low < ENOUGH || t->high < ENOUGH);
}

/* Is this handle of a kind that still needs checking? */
static int wanted(const struct tally *t, HANDLE handle)
{
    return (LONG)(LONG_PTR)handle < 0 ? t->high < ENOUGH : t->low < ENOUGH;
}

static void count(struct tally *t, HANDLE handle)
{
    if ((LONG)(LONG_PTR)handle < 0) t->high++; else t->low++;
}

static void check(struct tally *t, int ok, const char *what, HANDLE handle)
{
    if (ok) return;
    t->failed++;
    DbgPrint("[DCWIDTH] FAIL %s (handle %p)\n", what, handle);
}

/* Sign-extending the low 32 bits must give the handle back. */
static void check_width(struct tally *t, HANDLE handle)
{
    check(t, (HANDLE)(LONG_PTR)(LONG)(LONG_PTR)handle == handle, "not sign-extended", handle);
}

static int report(const char *name, const struct tally *t)
{
    int ok = !t->failed && t->low >= ENOUGH && t->high >= ENOUGH;
    DbgPrint("[DCWIDTH] %s " BITS " %s: %d handles with the top bit clear, %d with it set, %d failed checks\n",
             ok ? "PASS" : "FAIL", name, t->low, t->high, t->failed);
    return ok;
}

/* The DC of a window whose class has CS_OWNDC or CS_CLASSDC. */
static int window_dc(const char *name, UINT style)
{
    struct tally t = {0};
    WNDCLASSA wc = {0};
    int round;

    wc.style = style;
    wc.lpfnWndProc = DefWindowProcA;
    wc.hInstance = GetModuleHandleA(NULL);
    wc.lpszClassName = name;
    for (round = 0; more(&t, round); round++)
    {
        HWND hwnd;
        HDC hdc;

        /* A class's DC goes with the class, so that is made anew too. */
        if (!RegisterClassA(&wc)) { check(&t, 0, "RegisterClass", NULL); break; }
        hwnd = CreateWindowA(name, name, WS_POPUP, 0, 0, 20, 20, NULL, NULL, wc.hInstance, NULL);
        hdc = GetDC(hwnd);
        if (!hdc) { check(&t, 0, "GetDC", NULL); break; }
        if (wanted(&t, hdc))
        {
            count(&t, hdc);
            check_width(&t, hdc);
            check(&t, WindowFromDC(hdc) == hwnd, "WindowFromDC", hdc);
            check(&t, ReleaseDC(hwnd, hdc), "ReleaseDC", hdc);
            check(&t, WindowFromDC(hdc) == hwnd, "WindowFromDC after ReleaseDC", hdc);
            check(&t, GetDC(hwnd) == hdc, "second GetDC", hdc);
        }
        DestroyWindow(hwnd);
        UnregisterClassA(name, wc.hInstance);
    }
    return report(name, &t);
}

/* Selecting the bitmap that is already selected returns that bitmap. */
static int same_bitmap(void)
{
    struct tally t = {0};
    HDC hdc = CreateCompatibleDC(NULL);
    int round;

    for (round = 0; more(&t, round); round++)
    {
        HBITMAP bitmap = CreateBitmap(8, 8, 1, 1, NULL);
        HGDIOBJ old;

        if (!bitmap) { check(&t, 0, "CreateBitmap", NULL); break; }
        if (wanted(&t, bitmap))
        {
            count(&t, bitmap);
            check_width(&t, bitmap);
            old = SelectObject(hdc, bitmap);
            check(&t, old != NULL, "SelectObject", bitmap);
            check(&t, SelectObject(hdc, bitmap) == bitmap, "SelectObject again", bitmap);
            SelectObject(hdc, old);
        }
        DeleteObject(bitmap);
    }
    DeleteDC(hdc);
    return report("bitmap", &t);
}

/* A menu's handle, from a slot whose reuse count is run up until it starts again. */
static int menu_wrap(void)
{
    struct tally t = {0};
    UINT_PTR last = 0;
    int round, wrapped = 0;

    for (round = 0; round < USER_ROUNDS && !wrapped && t.failed < ENOUGH; round++)
    {
        HMENU menu = CreateMenu();
        UINT_PTR value = (UINT_PTR)menu;

        if (!menu) { check(&t, 0, "CreateMenu", NULL); break; }
        check_width(&t, menu);
        check(&t, (LONG)value > 0, "USER handle with the top bit set", menu);
        check(&t, HIWORD(value) != 0, "USER handle with no reuse count", menu);
        check(&t, IsMenu(menu), "IsMenu", menu);
        /* The same slot, and a lower count than last time. */
        wrapped = LOWORD(value) == LOWORD(last) && HIWORD(value) < HIWORD(last);
        last = value;
        check(&t, DestroyMenu(menu), "DestroyMenu", menu);
    }
    DbgPrint("[DCWIDTH] %s " BITS " menu: %d rounds, count %s, %d failed checks\n",
             wrapped && !t.failed ? "PASS" : "FAIL", round, wrapped ? "wrapped" : "never wrapped", t.failed);
    return wrapped && !t.failed;
}

#ifdef _WIN64
/* The 32-bit build of this program, which goes through WoW64. */
static int run_32bit(void)
{
    char path[MAX_PATH] = "";
    STARTUPINFOA si = {sizeof(si)};
    PROCESS_INFORMATION pi;
    DWORD code = 1;

    GetSystemWindowsDirectoryA(path, sizeof(path));
    lstrcpyA(path + 2, "\\dcwidth\\dcwidth32.exe");
    if (!CreateProcessA(path, NULL, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi))
    {
        DbgPrint("[DCWIDTH] FAIL cannot start %s: %lu\n", path, GetLastError());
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
    int ok = window_dc("OwnDC", CS_OWNDC);
    ok &= window_dc("ClassDC", CS_CLASSDC);
    ok &= same_bitmap();
    ok &= menu_wrap();
#ifdef _WIN64
    ok &= run_32bit();
    DbgPrint("[DCWIDTH] done VERDICT=%s\n", ok ? "PASS" : "FAIL");
#endif
    return !ok;
}
