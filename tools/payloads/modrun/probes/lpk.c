/* modrun probe: lpk (dll/win32/lpk -> lpk-rust, `rustconv port`), shipping Rust against the
 * pre-flip C.
 *
 * Staged twice, like rshell's: named lpk_c.exe it loads lpk_c.dll (the C oracle) from its own
 * directory, under any other name the system lpk.dll. Values only, never pointers.
 *
 * Covered: the bidi algorithm (bidi.c's BIDI_Reorder and the direction table) through
 * LpkGetCharacterPlacement with GCP_REORDER, which returns the visual string and the logical
 * -> visual order. Smoke draws only left-to-right text, so it never reorders anything. Plus
 * LpkPSMTextOut's prefix handling and LpkGetTextExtentExPoint's complex-script path. Widths
 * and extents come from the same gdi32/usp10 and font on both sides, so they must match too. */
#include <windows.h>
#include <stdio.h>

typedef DWORD(WINAPI *GCP)(HDC, LPCWSTR, INT, INT, GCP_RESULTSW *, DWORD, DWORD);
typedef INT(WINAPI *PSM)(HDC, int, int, LPCWSTR, int, DWORD);
typedef BOOL(WINAPI *GTEEP)(HDC, LPCWSTR, INT, INT, LPINT, LPINT, LPSIZE, DWORD, int);

static FARPROC need(HMODULE dll, const char *name)
{
    FARPROC f = GetProcAddress(dll, name);
    if (!f)
    {
        printf("missing export %s\n", name);
        fflush(stdout);
        ExitProcess(2);
    }
    return f;
}

/* Hebrew alef/bet/gimel, Arabic alef/lam/ain, and the explicit embedding controls. */
static const struct
{
    const char *name;
    const WCHAR *text;
} cases[] = {
    {"latin", L"abc def"},
    {"hebrew", L"\x05D0\x05D1\x05D2"},
    {"hebrew then latin", L"\x05D0\x05D1\x05D2 abc"},
    {"latin hebrew digits", L"abc \x05D0\x05D1\x05D2 123"},
    {"digits inside rtl", L"\x05D0 12 34 \x05D1"},
    {"arabic and digits", L"\x0627\x0644\x0639 45"},
    {"rle embedding", L"a\x202B" L"bc\x202C d"},
    {"rlo override", L"x\x202E" L"abc\x202C y"},
    {"neutrals between rtl", L"\x05D0 - \x05D1, \x05D2."},
    {"mirrored parens", L"\x05D0(\x05D1)"},
    {"paragraph separator", L"\x05D0 a\x2029" L"b \x05D1"},
    {"tab segment", L"\x05D0\tb\x05D1"},
};

static void reorder(GCP gcp, HDC dc, const char *name, const WCHAR *text, DWORD flags)
{
    WCHAR out[64];
    UINT order[64];
    GCP_RESULTSW r;
    int n = lstrlenW(text), i;
    DWORD ret;

    ZeroMemory(&r, sizeof(r));
    ZeroMemory(out, sizeof(out));
    for (i = 0; i < 64; i++)
        order[i] = 0xEEEE;
    r.lStructSize = sizeof(r);
    r.lpOutString = out;
    r.lpOrder = order;
    r.nGlyphs = n;
    ret = gcp(dc, text, n, 0, &r, flags, 0);
    printf("%s flags %lx: ret %08lx nglyphs %u out", name, flags, ret, r.nGlyphs);
    for (i = 0; i < n; i++)
        printf(" %04x", out[i]);
    printf(" order");
    for (i = 0; i < n; i++)
        printf(" %u", order[i]);
    printf("\n");
}

int main(void)
{
    WCHAR self[MAX_PATH];
    DWORD len = GetModuleFileNameW(NULL, self, MAX_PATH);
    HMODULE dll;
    HDC dc;
    unsigned i;

    if (len > 6 && !lstrcmpiW(self + len - 6, L"_c.exe"))
    {
        lstrcpyW(self + len - 4, L".dll");
        dll = LoadLibraryW(self);
    }
    else
        dll = LoadLibraryW(L"lpk.dll");
    if (!dll)
    {
        printf("LoadLibrary failed %lu\n", GetLastError());
        return 1;
    }
    GCP pGcp = (GCP)need(dll, "LpkGetCharacterPlacement");
    PSM pPsm = (PSM)need(dll, "LpkPSMTextOut");
    GTEEP pExtent = (GTEEP)need(dll, "LpkGetTextExtentExPoint");
    need(dll, "LpkEditControl");

    dc = CreateCompatibleDC(NULL);
    SelectObject(dc, GetStockObject(DEFAULT_GUI_FONT));

    for (i = 0; i < sizeof(cases) / sizeof(cases[0]); i++)
    {
        reorder(pGcp, dc, cases[i].name, cases[i].text, GCP_REORDER);
        reorder(pGcp, dc, cases[i].name, cases[i].text, GCP_REORDER | GCP_CLASSIN);
    }

    /* PSM_PrepareToDraw / PSM_FindLastPrefix: the width says which characters were drawn. */
    {
        static const WCHAR *psm[] = {L"&File", L"a&&b", L"&a&b", L"plain", L"end&"};
        static const DWORD how[] = {0, DT_NOPREFIX, DT_HIDEPREFIX, DT_PREFIXONLY};
        unsigned p, h;
        for (p = 0; p < 5; p++)
            for (h = 0; h < 4; h++)
                printf("psm '%ls' %lx -> %d\n", psm[p], how[h], pPsm(dc, 0, 0, psm[p], lstrlenW(psm[p]), how[h]));
        printf("psm empty -> %d\n", pPsm(dc, 0, 0, L"", 0, 0));
    }

    /* The complex (usp10) path and the plain fallback. */
    {
        static const WCHAR *ext[] = {L"abcdef", L"\x05D0\x05D1\x05D2 abc"};
        unsigned e;
        for (e = 0; e < 2; e++)
        {
            INT fit = -1, dx[16] = {0}, n = lstrlenW(ext[e]), k;
            SIZE sz = {-1, -1};
            BOOL ok = pExtent(dc, ext[e], n, 20, &fit, dx, &sz, 0, 0);
            printf("extent %u: %d fit %d size %ld %ld dx", e, ok, fit, sz.cx, sz.cy);
            for (k = 0; k < n; k++)
                printf(" %d", dx[k]);
            printf("\n");
        }
        printf("extent null size %d\n", pExtent(dc, L"a", 1, 0, NULL, NULL, NULL, 0, 0));
    }

    DeleteDC(dc);
    printf("probe done\n");
    fflush(stdout);
    return 0;
}
