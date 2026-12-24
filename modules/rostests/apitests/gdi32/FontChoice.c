/*
 * PROJECT:     ReactOS api tests
 * LICENSE:     GPL-2.0-or-later (https://spdx.org/licenses/GPL-2.0-or-later)
 * PURPOSE:     The font a LOGFONT gets follows the fonts that are installed now, for this process
 */

#include "precomp.h"

/* Fonts in our resources that no system has. */
#define FONT_LATER   "PanosePitchTest"
#define FONT_PRIVATE "ReactOSTestTahoma"

/* A new HFONT each time: the choice is made when a font is first used. */
static BOOL Gets(const char *Face)
{
    char Got[LF_FACESIZE] = "";
    HDC hdc = CreateCompatibleDC(NULL);
    HFONT hFont = CreateFontA(-16, 0, 0, 0, FW_NORMAL, FALSE, FALSE, FALSE, DEFAULT_CHARSET,
                              OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, DEFAULT_QUALITY,
                              DEFAULT_PITCH | FF_DONTCARE, Face);
    HGDIOBJ hOld = SelectObject(hdc, hFont);

    ok(GetTextFaceA(hdc, sizeof(Got), Got) != 0, "GetTextFace failed\n");
    trace("asked for '%s', got '%s'\n", Face, Got);
    SelectObject(hdc, hOld);
    DeleteObject(hFont);
    DeleteDC(hdc);
    return strcmp(Got, Face) == 0;
}

static HANDLE AddPrivate(const char *Face)
{
    char Name[64];
    DWORD Count = 0;
    HRSRC hRes;
    HANDLE hFont;

    sprintf(Name, "%s.ttf", Face);
    hRes = FindResourceA(NULL, Name, (LPCSTR)RT_RCDATA);
    ok(hRes != NULL, "no resource %s\n", Name);
    if (!hRes)
        return NULL;
    hFont = AddFontMemResourceEx(LockResource(LoadResource(NULL, hRes)),
                                 SizeofResource(NULL, hRes), NULL, &Count);
    ok(hFont != NULL && Count != 0, "%s: %p, %lu fonts\n", Face, hFont, Count);
    return hFont;
}

static void RunChild(void)
{
    char Path[MAX_PATH], Command[MAX_PATH + 32];
    STARTUPINFOA Info = { sizeof(Info) };
    PROCESS_INFORMATION Process;
    BOOL Ret;

    GetModuleFileNameA(NULL, Path, sizeof(Path));
    sprintf(Command, "\"%s\" FontChoice child", Path);
    Ret = CreateProcessA(Path, Command, NULL, NULL, FALSE, 0, NULL, NULL, &Info, &Process);
    ok(Ret, "error %lu\n", GetLastError());
    if (!Ret)
        return;
    winetest_wait_child_process(Process.hProcess);
    CloseHandle(Process.hThread);
    CloseHandle(Process.hProcess);
}

/* How long it takes to choose fonts, and to draw a page of text with them. */
static void Speed(void)
{
    static const char *Faces[] = { "Tahoma", "Arial", "Courier New", "Times New Roman",
                                   "MS Shell Dlg", "Marlett", "Microsoft Sans Serif", "No Such Font" };
    static const char Text[] = "The quick brown fox jumps over the lazy dog, 0123456789 times.";
    LARGE_INTEGER Freq, t0, t1;
    LONGLONG Choose = 0, Draw = 0;
    HDC hdc = CreateCompatibleDC(NULL);
    HBITMAP hbm = CreateBitmap(800, 600, 1, 32, NULL);
    HGDIOBJ hOld = SelectObject(hdc, hbm);
    TEXTMETRICA tm;
    int Pass, i, y;

    QueryPerformanceFrequency(&Freq);
    /* The first pass loads faces and glyphs and doesn't count. */
    for (Pass = 0; Pass < 21; Pass++)
    {
        for (i = 0; i < (int)_countof(Faces); i++)
        {
            HFONT hFont = CreateFontA(-12, 0, 0, 0, FW_NORMAL, FALSE, FALSE, FALSE, DEFAULT_CHARSET,
                                      OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, DEFAULT_QUALITY,
                                      DEFAULT_PITCH | FF_DONTCARE, Faces[i]);
            HGDIOBJ hOldFont = SelectObject(hdc, hFont);

            QueryPerformanceCounter(&t0);
            GetTextMetricsA(hdc, &tm);
            QueryPerformanceCounter(&t1);
            if (Pass)
                Choose += t1.QuadPart - t0.QuadPart;
            for (y = 0; y < 600; y += 100)
                TextOutA(hdc, 0, y + i * 12, Text, sizeof(Text) - 1);
            GdiFlush();
            QueryPerformanceCounter(&t0);
            if (Pass)
                Draw += t0.QuadPart - t1.QuadPart;
            SelectObject(hdc, hOldFont);
            DeleteObject(hFont);
        }
    }
    trace("choosing a font: %lu ns, drawing six lines with it: %lu ns\n",
          (ULONG)(Choose * 1000000000 / Freq.QuadPart / (20 * _countof(Faces))),
          (ULONG)(Draw * 1000000000 / Freq.QuadPart / (20 * _countof(Faces))));
    SelectObject(hdc, hOld);
    DeleteObject(hbm);
    DeleteDC(hdc);
}

START_TEST(FontChoice)
{
    char **argv;
    HANDLE hFont;

    if (winetest_get_mainargs(&argv) > 2)
    {
        /* The parent has this font, for itself only. */
        ok(!Gets(FONT_PRIVATE), "another process's private font\n");
        return;
    }

    /* The first request comes before the font does. */
    ok(!Gets(FONT_LATER), "the font is there already\n");
    hFont = AddPrivate(FONT_LATER);
    ok(Gets(FONT_LATER), "still the substitute after the font was added\n");
    if (hFont)
        ok(RemoveFontMemResourceEx(hFont), "error %lu\n", GetLastError());
    ok(!Gets(FONT_LATER), "still there after its removal\n");

    /* A private font is chosen in its own process and in no other. */
    hFont = AddPrivate(FONT_PRIVATE);
    ok(Gets(FONT_PRIVATE), "the process doesn't get its own font\n");
    RunChild();
    ok(Gets(FONT_PRIVATE), "lost after another process asked for it\n");
    if (hFont)
        ok(RemoveFontMemResourceEx(hFont), "error %lu\n", GetLastError());

    Speed();
}
