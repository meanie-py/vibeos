/* dcwidth - a GDI handle whose top bit is set must still be the handle win32k gave out.
 *
 * The top byte of a GDI handle counts how often its slot was used. From 0x80 on, WoW64 passes a
 * 32-bit program's handle sign-extended (0xFFFFFFFF8xxxxxxx), while win32k keeps it zero-extended.
 * Code that compares all 64 bits then misses it: WindowFromDC found no window and ReleaseDC failed
 * for a window's own DC or its class's, on the runs where the DC happened to get such a slot.
 *
 * Each case makes and destroys its object until the handle has had its top bit both clear and set,
 * so this 32-bit program does not depend on luck. A case that never sees both fails.
 */
#include <windows.h>

ULONG __cdecl DbgPrint(PCSTR Format, ...);

#define ENOUGH 3     /* handles of each kind to check */
#define ROUNDS 20000 /* a slot is free again after each round, and its count wraps at 256 */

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

static int report(const char *name, const struct tally *t)
{
    int ok = !t->failed && t->low >= ENOUGH && t->high >= ENOUGH;
    DbgPrint("[DCWIDTH] %s %s: %d handles with the top bit clear, %d with it set, %d failed checks\n",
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

int main(void)
{
    int ok = window_dc("OwnDC", CS_OWNDC);
    ok &= window_dc("ClassDC", CS_CLASSDC);
    ok &= same_bitmap();
    DbgPrint("[DCWIDTH] done VERDICT=%s\n", ok ? "PASS" : "FAIL");
    return !ok;
}
