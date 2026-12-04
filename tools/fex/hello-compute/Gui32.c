/*
 * gui32.exe — the i386 GUI-syscall guest for WoW64 M4/wow64win
 * (docs/engineering/wow64-plan.md). Built with the llvm-mingw i686 target,
 * no CRT (plain _start entry, same as Hello32.c), but with REAL imports:
 * kernel32 + gdi32, loaded through the genuine 32-bit loader under FEX.
 * It exercises the win32k thunk table WITHOUT user-mode callbacks:
 * a direct display DC (NtGdiOpenDCW via CreateDCA) + PatBlt + GetPixel.
 *
 * Verdict contract (same as hello32): exit code 0x600D on PASS; distinct
 * 0xBADx codes name the failing rung so serial alone triages. The winlogon
 * harness (TryStartWow64Gui) logs the exit code.
 *
 * It draws a magenta rectangle at the top-left of the live desktop, then puts
 * back what was there: the readback is the proof, and an unrestored rectangle
 * stayed on every amd64 smoke screenshot over the "My Computer" icon until
 * explorer happened to repaint it (taken for a rendering bug, 2026-12-04). The
 * restore is GDI-only (a memory DC), so the rung still needs no user32.
 */

#include <windows.h>

/* Distinct exit codes per rung */
#define GUI32_FAIL_CREATEDC   0xBAD1
#define GUI32_FAIL_PATBLT     0xBAD2
#define GUI32_WARN_GETPIXEL   0x600E /* drew fine, readback mismatched (fb readback support) */
#define GUI32_PASS            0x600D

static void Report(const char *msg)
{
    /* OutputDebugStringA reaches serial via the guest DbgPrint forwarding
     * (int 2d DebugService -> [GUEST32] in the wow64 VEH). */
    OutputDebugStringA(msg);
}

int start(void) /* cdecl: i386 symbol is _start, matching -Wl,-e,_start */
{
    HDC dc;
    HBRUSH brush, old;
    HDC save_dc;
    HBITMAP save_bm = NULL, save_old = NULL;
    COLORREF px;
    int attempt;

    Report("[gui32] start: CreateDCA(DISPLAY)\n");
    dc = CreateDCA("DISPLAY", NULL, NULL, NULL);
    if (!dc)
    {
        Report("[gui32] FAIL: CreateDCA returned NULL\n");
        ExitProcess(GUI32_FAIL_CREATEDC);
    }

    /* Keep what is under the rectangle; best effort, a failure only skips the restore. */
    save_dc = CreateCompatibleDC(dc);
    if (save_dc)
        save_bm = CreateCompatibleBitmap(dc, 160, 120);
    if (save_bm)
    {
        save_old = (HBITMAP)SelectObject(save_dc, save_bm);
        if (!BitBlt(save_dc, 0, 0, 160, 120, dc, 8, 8, SRCCOPY))
        {
            SelectObject(save_dc, save_old);
            DeleteObject(save_bm);
            save_bm = NULL;
        }
    }

    Report("[gui32] display DC ok; PatBlt 160x120 magenta\n");
    brush = CreateSolidBrush(RGB(255, 0, 255));
    old = (HBRUSH)SelectObject(dc, brush);

    /* Readback is a soft rung: some display drivers don't support GetPixel
     * on the screen DC; the draw already proves the win32k path.
     *
     * The display DC is the live desktop, and the top-left corner is where
     * explorer paints its icons: a repaint landing between PatBlt and
     * GetPixel reads back the desktop, not our rectangle (0x600e, about 1 in
     * 15 arm64 runs, e.g. 20261122-142936-4WjeDg). A readback that does not
     * work fails every attempt; one that was painted over does not, so draw
     * and read again a few times before calling it a mismatch. */
    for (attempt = 1; ; attempt++)
    {
        if (!PatBlt(dc, 8, 8, 160, 120, PATCOPY))
        {
            Report("[gui32] FAIL: PatBlt returned FALSE\n");
            ExitProcess(GUI32_FAIL_PATBLT);
        }
        GdiFlush();
        px = GetPixel(dc, 20, 20);
        if (px == RGB(255, 0, 255) || attempt == 5)
            break;
        Sleep(100);
    }
    SelectObject(dc, old);
    DeleteObject(brush);
    if (save_bm)
    {
        BitBlt(dc, 8, 8, 160, 120, save_dc, 0, 0, SRCCOPY);
        GdiFlush();
        SelectObject(save_dc, save_old);
        DeleteObject(save_bm);
    }
    if (save_dc)
        DeleteDC(save_dc);
    DeleteDC(dc);
    if (px != RGB(255, 0, 255))
    {
        Report("[gui32] PASS(draw) but GetPixel readback mismatched on all 5 attempts\n");
        ExitProcess(GUI32_WARN_GETPIXEL);
    }
    {
        /* Logged on every run, so a rising count shows before it reaches 5. */
        char Msg[] = "[gui32] readback matched on attempt ?\n";
        Msg[sizeof(Msg) - 3] = (char)('0' + attempt);
        Report(Msg);
    }

    Report("[gui32] PASS: 32-bit GDI drew on the host desktop and read it back\n");
    ExitProcess(GUI32_PASS);
    return 0; /* unreachable */
}
