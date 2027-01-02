/*
 * PROJECT:     ReactOS api tests
 * LICENSE:     GPL-2.0-or-later (https://spdx.org/licenses/GPL-2.0-or-later)
 * PURPOSE:     The font a LOGFONT gets follows the fonts that are installed now, for this process
 */

#include "precomp.h"

/* Fonts in our resources that no system has. */
#define FONT_LATER   "PanosePitchTest"
#define FONT_PRIVATE "ReactOSTestTahoma"

static volatile BOOL Quiet;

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
    if (!Quiet)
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
    LONGLONG Choose = 0, Draw = 0, First = 0;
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
            else
                First += t0.QuadPart - t1.QuadPart;
            SelectObject(hdc, hOldFont);
            DeleteObject(hFont);
        }
    }
    trace("choosing a font: %lu ns, drawing six lines with it: %lu ns\n",
          (ULONG)(Choose * 1e9 / Freq.QuadPart / (20 * _countof(Faces))),
          (ULONG)(Draw * 1e9 / Freq.QuadPart / (20 * _countof(Faces))));
    trace("the first six lines: %lu ns\n", (ULONG)(First * 1e9 / Freq.QuadPart / _countof(Faces)));
    SelectObject(hdc, hOld);
    DeleteObject(hbm);
    DeleteDC(hdc);
}

/* A page whose every word has a font of its own, as an editor or a browser draws it. */
static void Page(void)
{
    static const char *Faces[] = { "Tahoma", "Arial", "Courier New", "Times New Roman", "MS Shell Dlg",
                                   "Microsoft Sans Serif", "No Such Font" };
    static const char Word[] = "Typography";
    LARGE_INTEGER Freq, t0, t1;
    HDC hdc = CreateCompatibleDC(NULL);
    HBITMAP hbm = CreateBitmap(800, 600, 1, 32, NULL);
    HGDIOBJ hOld = SelectObject(hdc, hbm);
    int Pass, n;

    QueryPerformanceFrequency(&Freq);
    for (Pass = 0; Pass < 4; Pass++)
    {
        QueryPerformanceCounter(&t0);
        for (n = 0; n < 7 * 10 * 4; n++)
        {
            HFONT hFont = CreateFontA(-(10 + n / 7 % 10), 0, 0, 0, (n / 70 & 1) ? FW_BOLD : FW_NORMAL,
                                      n / 140, FALSE, FALSE, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS,
                                      CLIP_DEFAULT_PRECIS, DEFAULT_QUALITY, DEFAULT_PITCH, Faces[n % 7]);
            HGDIOBJ hOldFont = SelectObject(hdc, hFont);

            TextOutA(hdc, n % 7 * 110, n / 7 * 14, Word, sizeof(Word) - 1);
            SelectObject(hdc, hOldFont);
            DeleteObject(hFont);
        }
        GdiFlush();
        QueryPerformanceCounter(&t1);
        trace("a page of 280 words, each with its own font, pass %d: %lu us\n", Pass,
              (ULONG)((t1.QuadPart - t0.QuadPart) * 1e6 / Freq.QuadPart));
    }
    SelectObject(hdc, hOld);
    DeleteObject(hbm);
    DeleteDC(hdc);
}

/* Going back and forth between two fonts that exist, as an editor with colours does: each keeps
 * the font chosen for it, so this costs no search. */
static void Switches(void)
{
    LARGE_INTEGER Freq, t0, t1, t2;
    HDC hdc = CreateCompatibleDC(NULL);
    HFONT hFont[2];
    HGDIOBJ hOld;
    SIZE Size;
    int i;

    hFont[0] = CreateFontA(-12, 0, 0, 0, FW_NORMAL, FALSE, FALSE, FALSE, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS,
                           CLIP_DEFAULT_PRECIS, DEFAULT_QUALITY, DEFAULT_PITCH, "Courier New");
    hFont[1] = CreateFontA(-12, 0, 0, 0, FW_BOLD, FALSE, FALSE, FALSE, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS,
                           CLIP_DEFAULT_PRECIS, DEFAULT_QUALITY, DEFAULT_PITCH, "Courier New");
    hOld = SelectObject(hdc, hFont[1]);
    GetTextExtentPoint32A(hdc, "x", 1, &Size);
    SelectObject(hdc, hFont[0]);
    GetTextExtentPoint32A(hdc, "x", 1, &Size);

    QueryPerformanceFrequency(&Freq);
    QueryPerformanceCounter(&t0);
    for (i = 0; i < 10000; i++)
        GetTextExtentPoint32A(hdc, "x", 1, &Size);
    QueryPerformanceCounter(&t1);
    for (i = 0; i < 10000; i++)
    {
        SelectObject(hdc, hFont[i & 1]);
        GetTextExtentPoint32A(hdc, "x", 1, &Size);
    }
    QueryPerformanceCounter(&t2);
    trace("measuring a letter 10000 times: %lu us, and switching the font each time: %lu us\n",
          (ULONG)((t1.QuadPart - t0.QuadPart) * 1e6 / Freq.QuadPart),
          (ULONG)((t2.QuadPart - t1.QuadPart) * 1e6 / Freq.QuadPart));

    SelectObject(hdc, hOld);
    DeleteObject(hFont[0]);
    DeleteObject(hFont[1]);
    DeleteDC(hdc);
}

/* One line per name, to compare the choices of two builds: nothing here is a requirement. */
static void Choices(void)
{
    static const char *Faces[] = { "Tahoma", "Arial", "Courier New", "Times New Roman", "MS Shell Dlg",
                                   "Marlett", "Microsoft Sans Serif", "MS Sans Serif", "No Such Font", "" };
    static const int Heights[] = { 0, -1, -11, -16, 13, 24, -72 };
    static const BYTE CharSets[] = { DEFAULT_CHARSET, ANSI_CHARSET, SYMBOL_CHARSET, RUSSIAN_CHARSET };
    static const BYTE Pitches[] = { DEFAULT_PITCH | FF_DONTCARE, FIXED_PITCH | FF_MODERN,
                                    VARIABLE_PITCH | FF_ROMAN };
    HDC hdc = CreateCompatibleDC(NULL);
    int f, n;

    for (f = 0; f < (int)_countof(Faces); f++)
    {
        ULONG Hash = 2166136261u;

        for (n = 0; n < 7 * 4 * 3 * 2 * 2 * 2; n++)
        {
            int k = n, Height, CharSet, Pitch, Width, Weight;
            char Got[LF_FACESIZE + 80] = "", *p;
            TEXTMETRICA tm;
            HFONT hFont;

            Height = Heights[k % 7]; k /= 7;
            CharSet = CharSets[k % 4]; k /= 4;
            Pitch = Pitches[k % 3]; k /= 3;
            Width = (k % 2) * 8; k /= 2;
            Weight = (k % 2) ? FW_BOLD : FW_NORMAL; k /= 2;
            hFont = CreateFontA(Height, Width, 0, 0, Weight, k, FALSE, FALSE, CharSet, OUT_DEFAULT_PRECIS,
                                CLIP_DEFAULT_PRECIS, DEFAULT_QUALITY, Pitch, Faces[f]);
            SelectObject(hdc, hFont);
            GetTextFaceA(hdc, LF_FACESIZE, Got);
            GetTextMetricsA(hdc, &tm);
            sprintf(Got + strlen(Got), " %ld %ld %ld %d %d", tm.tmHeight, tm.tmAveCharWidth, tm.tmWeight,
                    tm.tmItalic, tm.tmCharSet);
            for (p = Got; *p; p++)
                Hash = (Hash ^ (BYTE)*p) * 16777619u;
            DeleteObject(SelectObject(hdc, GetStockObject(SYSTEM_FONT)));
        }
        trace("choices for '%s': %08lx\n", Faces[f], Hash);
    }
    DeleteDC(hdc);
}

/* Requests that were never made before, so that nothing can remember their answer. */
static void NewRequests(void)
{
    LARGE_INTEGER Freq, t0, t1;
    LONGLONG Ticks = 0;
    HDC hdc = CreateCompatibleDC(NULL);
    TEXTMETRICA tm;
    int i;

    QueryPerformanceFrequency(&Freq);
    for (i = 0; i < 200; i++)
    {
        HFONT hFont = CreateFontA(-(10 + i), 0, 0, 0, FW_NORMAL + i, FALSE, FALSE, FALSE, DEFAULT_CHARSET,
                                  OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, DEFAULT_QUALITY,
                                  DEFAULT_PITCH | FF_DONTCARE, "Tahoma");

        SelectObject(hdc, hFont);
        QueryPerformanceCounter(&t0);
        GetTextMetricsA(hdc, &tm);
        QueryPerformanceCounter(&t1);
        Ticks += t1.QuadPart - t0.QuadPart;
        DeleteObject(SelectObject(hdc, GetStockObject(SYSTEM_FONT)));
    }
    trace("choosing a font for a new request: %lu ns\n", (ULONG)(Ticks * 1e9 / Freq.QuadPart / 200));
    DeleteDC(hdc);
}

/* A font object whose font was removed chooses again at its next use. */
static void Removed(void)
{
    static const char Text[] = "ABC abc";
    HDC hdc = CreateCompatibleDC(NULL);
    HANDLE hResource = AddPrivate(FONT_LATER);
    HFONT hFont = CreateFontA(-16, 0, 0, 0, FW_NORMAL, FALSE, FALSE, FALSE, DEFAULT_CHARSET,
                              OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, DEFAULT_QUALITY,
                              DEFAULT_PITCH | FF_DONTCARE, FONT_LATER);
    char Got[LF_FACESIZE] = "";
    SIZE Before, After;
    HGDIOBJ hOld = SelectObject(hdc, hFont);

    ok(GetTextFaceA(hdc, sizeof(Got), Got) != 0, "GetTextFace failed\n");
    ok(!strcmp(Got, FONT_LATER), "got '%s'\n", Got);
    ok(GetTextExtentPoint32A(hdc, Text, sizeof(Text) - 1, &Before), "GetTextExtentPoint32 failed\n");
    ok(RemoveFontMemResourceEx(hResource), "error %lu\n", GetLastError());

    ok(TextOutA(hdc, 0, 0, Text, sizeof(Text) - 1), "TextOut failed\n");
    ok(GetTextFaceA(hdc, sizeof(Got), Got) != 0, "GetTextFace failed\n");
    ok(strcmp(Got, FONT_LATER) != 0, "still the removed font\n");
    ok(GetTextExtentPoint32A(hdc, Text, sizeof(Text) - 1, &After), "GetTextExtentPoint32 failed\n");
    ok(After.cx != Before.cx, "still as wide as with the removed font, %ld\n", After.cx);

    SelectObject(hdc, hOld);
    ok(DeleteObject(hFont), "DeleteObject failed\n");
    DeleteDC(hdc);
}

static volatile LONG Stop, Chosen;

static DWORD WINAPI Chooser(LPVOID Unused)
{
    while (!Stop)
    {
        Gets(FONT_LATER);
        Chosen++;
    }
    return 0;
}

/* A search that is under way while the font comes or goes must not leave its answer behind. */
static void Together(void)
{
    HANDLE hThread;
    LONG First;
    int i;

    Quiet = TRUE;
    hThread = CreateThread(NULL, 0, Chooser, NULL, 0, NULL);
    for (i = 0; !Chosen && i < 1000; i++)
        Sleep(10);
    ok(Chosen != 0, "the other thread chose nothing in ten seconds\n");
    First = Chosen;
    for (i = 0; i < 200; i++)
    {
        HANDLE hFont = AddPrivate(FONT_LATER);

        ok(Gets(FONT_LATER), "round %d: not found after it was added\n", i);
        ok(RemoveFontMemResourceEx(hFont), "round %d: error %lu\n", i, GetLastError());
        ok(!Gets(FONT_LATER), "round %d: found after it was removed\n", i);
    }
    Stop = TRUE;
    ok(WaitForSingleObject(hThread, 30000) == WAIT_OBJECT_0, "the other thread hangs\n");
    CloseHandle(hThread);
    Quiet = FALSE;
    trace("the other thread chose %ld times meanwhile\n", Chosen - First);
}

/* The ink of " l", drawn upwards on a fresh bitmap: a letter lying on its side is wider than
 * high. Each round takes a new size, so that no glyph has been drawn before. */
static void Rotated(void)
{
    int Round;

    for (Round = 0; Round < 4; Round++)
    {
        static const int cx = 200, cy = 200;
        HDC hdc = CreateCompatibleDC(NULL);
        HBITMAP hbm = CreateBitmap(cx, cy, 1, 1, NULL);
        HGDIOBJ hbmOld = SelectObject(hdc, hbm);
        HFONT hFont = CreateFontA(-61 - Round, 0, 900, 900, FW_NORMAL, FALSE, FALSE, FALSE,
                                  ANSI_CHARSET, OUT_TT_ONLY_PRECIS, CLIP_DEFAULT_PRECIS,
                                  NONANTIALIASED_QUALITY, DEFAULT_PITCH, "Arial");
        HGDIOBJ hOld = SelectObject(hdc, hFont);
        int x, y, Left = cx, Right = -1, Top = cy, Bottom = -1;

        PatBlt(hdc, 0, 0, cx, cy, WHITENESS);
        if (Round & 1)
        {
            SetTextAlign(hdc, TA_UPDATECP);
            MoveToEx(hdc, 50, 150, NULL);
        }
        ok(TextOutA(hdc, 50, 150, " l", 2), "round %d: TextOut failed\n", Round);
        for (y = 0; y < cy; y++)
        {
            for (x = 0; x < cx; x++)
            {
                if (GetPixel(hdc, x, y) != 0)
                    continue;
                Left = min(Left, x);
                Right = max(Right, x);
                Top = min(Top, y);
                Bottom = max(Bottom, y);
            }
        }
        ok(Right - Left > 2 * (Bottom - Top) && Bottom >= Top,
           "round %d: the letter is %d wide and %d high\n",
           Round, Right - Left + 1, Bottom - Top + 1);

        SelectObject(hdc, hOld);
        DeleteObject(hFont);
        SelectObject(hdc, hbmOld);
        DeleteObject(hbm);
        DeleteDC(hdc);
    }
}

/* A font object gives back what it was made with, but no design axes. */
static void GivenBack(void)
{
    ENUMLOGFONTEXDVA InA, CopyA;
    ENUMLOGFONTEXDVW In, Out;
    HFONT hFont;
    DWORD Axes;
    int Size;

    for (Axes = 0; Axes <= MM_MAX_NUMAXES; Axes += MM_MAX_NUMAXES / 2)
    {
        ZeroMemory(&In, sizeof(In));
        In.elfEnumLogfontEx.elfLogFont.lfHeight = -20;
        lstrcpyW(In.elfEnumLogfontEx.elfLogFont.lfFaceName, L"Arial");
        In.elfDesignVector.dvReserved = STAMP_DESIGNVECTOR;
        In.elfDesignVector.dvNumAxes = Axes;
        hFont = CreateFontIndirectExW(&In);
        ok(hFont != NULL, "%lu axes: no font\n", Axes);
        ZeroMemory(&Out, sizeof(Out));
        Size = GetObjectW(hFont, sizeof(Out), &Out);
        ok(Size == (int)FIELD_OFFSET(ENUMLOGFONTEXDVW, elfDesignVector.dvValues),
           "%lu axes: size %d\n", Axes, Size);
        ok(Out.elfDesignVector.dvReserved == STAMP_DESIGNVECTOR, "%lu axes: stamp %lx\n",
           Axes, Out.elfDesignVector.dvReserved);
        ok(Out.elfDesignVector.dvNumAxes == 0, "%lu axes: still %lu\n", Axes, Out.elfDesignVector.dvNumAxes);
        ok(Out.elfEnumLogfontEx.elfLogFont.lfHeight == -20, "%lu axes: height %ld\n",
           Axes, Out.elfEnumLogfontEx.elfLogFont.lfHeight);
        DeleteObject(hFont);
    }
    In.elfDesignVector.dvNumAxes = MM_MAX_NUMAXES + 1;
    hFont = CreateFontIndirectExW(&In);
    ok(hFont == NULL, "a font with too many axes\n");

    /* The ANSI function leaves its argument alone and converts the names. */
    ZeroMemory(&InA, sizeof(InA));
    InA.elfEnumLogfontEx.elfLogFont.lfHeight = -20;
    lstrcpyA(InA.elfEnumLogfontEx.elfLogFont.lfFaceName, "Arial");
    lstrcpyA((char *)InA.elfEnumLogfontEx.elfFullName, "Full");
    lstrcpyA((char *)InA.elfEnumLogfontEx.elfStyle, "Style");
    lstrcpyA((char *)InA.elfEnumLogfontEx.elfScript, "Script");
    CopyA = InA;
    hFont = CreateFontIndirectExA(&InA);
    ok(hFont != NULL, "no font\n");
    ok(!memcmp(&InA, &CopyA, sizeof(InA)), "the argument changed\n");
    ZeroMemory(&Out, sizeof(Out));
    GetObjectW(hFont, sizeof(Out), &Out);
    ok(Out.elfEnumLogfontEx.elfLogFont.lfHeight == -20, "height %ld\n", Out.elfEnumLogfontEx.elfLogFont.lfHeight);
    ok(!lstrcmpW(Out.elfEnumLogfontEx.elfLogFont.lfFaceName, L"Arial"), "face %S\n",
       Out.elfEnumLogfontEx.elfLogFont.lfFaceName);
    ok(!lstrcmpW(Out.elfEnumLogfontEx.elfFullName, L"Full"), "name %S\n", Out.elfEnumLogfontEx.elfFullName);
    ok(!lstrcmpW(Out.elfEnumLogfontEx.elfStyle, L"Style"), "style %S\n", Out.elfEnumLogfontEx.elfStyle);
    ok(!lstrcmpW(Out.elfEnumLogfontEx.elfScript, L"Script"), "script %S\n", Out.elfEnumLogfontEx.elfScript);
    DeleteObject(hFont);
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

    Removed();
    Rotated();
    GivenBack();
    Together();
    Speed();
    Page();
    Switches();
    NewRequests();
    Choices();
}
