/* Copy-on-write views: what a written page answers afterwards, and what a locked write into it does. */
#include <stdio.h>
#include <windows.h>
#define PG 4096
static int bad;
static __declspec(align(4096)) unsigned char data_page[2 * PG] = {1};
static void say(const char *f, ...) {
    char b[300];
    va_list a;
    va_start(a, f);
    vsnprintf(b, sizeof b, f, a);
    va_end(a);
    OutputDebugStringA(b);
}
static void ck(const char *w, int ok, unsigned long got, unsigned long want) {
    if (!ok)
        bad++;
    say("[VIEWPROT] copy: %s %s got %lx want %lx\n", ok ? "ok  " : "FAIL", w, got, want);
}
static int all(const unsigned char *p, unsigned char v) {
    for (int i = 0; i < PG; i++)
        if (p[i] != v)
            return i + 1;
    return 0;
}
static DWORD prot(void *p) {
    MEMORY_BASIC_INFORMATION m = {0};
    return VirtualQuery(p, &m, sizeof m) ? m.Protect : ~0u;
}
static HANDLE hf;
static unsigned char want[PG];
static void readinto(const char *w, unsigned char *p) {
    DWORD n = 0;
    char t[100];
    say("[VIEWPROT] copy: locked read into %s\n", w);
    SetFilePointer(hf, 0, NULL, FILE_BEGIN);
    BOOL ok = ReadFile(hf, p, PG, &n, NULL);
    sprintf(t, "%s: read", w);
    ck(t, ok && n == PG, ok ? n : GetLastError(), PG);
    sprintf(t, "%s: content", w);
    ck(t, !memcmp(p, want, PG), p[0], want[0]);
}
int cow_test(void) {
    SYSTEM_INFO si;
    DWORD o, n;
    GetSystemInfo(&si);
    say("[VIEWPROT] copy: start, %lu processors, pointers %u bytes\n", si.dwNumberOfProcessors,
        (unsigned)sizeof(void *));
    HANDLE s = CreateFileMappingA(INVALID_HANDLE_VALUE, NULL, PAGE_READWRITE, 0, 16 * PG, NULL);
    unsigned char *a = MapViewOfFile(s, FILE_MAP_WRITE, 0, 0, 0),
                  *b = MapViewOfFile(s, FILE_MAP_COPY, 0, 0, 0);
    ck("views", a && b, GetLastError(), 0);
    if (!a || !b)
        goto end;
    for (int i = 0; i < 16; i++)
        memset(a + i * PG, 0x10 + i, PG);
    ck("protection before a write", prot(b) == PAGE_WRITECOPY, prot(b), PAGE_WRITECOPY);
    /* page 0: read first, then written; page 1: written at once */
    ck("view shows the section", !all(b, 0x10), b[0], 0x10);
    memset(b, 0xA0, PG);
    memset(b + PG, 0xA1, PG);
    ck("copy holds the write", !all(b, 0xA0) && !all(b + PG, 0xA1), b[0], 0xA0);
    ck("section unchanged", !all(a, 0x10) && !all(a + PG, 0x11), a[0], 0x10);
    ck("protection after a write", prot(b) == PAGE_READWRITE, prot(b), PAGE_READWRITE);
    ck("next page's protection", prot(b + 2 * PG) == PAGE_WRITECOPY, prot(b + 2 * PG), PAGE_WRITECOPY);
    memset(a, 0x55, PG);
    ck("copy stays apart", !all(b, 0xA0), b[0], 0xA0);
    memset(a, 0x10, PG);
    o = 0;
    ck("to read-only", VirtualProtect(b, PG, PAGE_READONLY, &o), GetLastError(), 0);
    ck("old protection", o == PAGE_READWRITE, o, PAGE_READWRITE);
    ck("protection now", prot(b) == PAGE_READONLY, prot(b), PAGE_READONLY);
    ck("read-write is refused for a copy view", !VirtualProtect(b, PG, PAGE_READWRITE, &o), 0, 0);
    ck("back to write-copy", VirtualProtect(b, PG, PAGE_WRITECOPY, &o), GetLastError(), 0);
    say("[VIEWPROT] copy: protection %lx after write-copy\n", prot(b));
    ck("content kept", !all(b, 0xA0), b[0], 0xA0);
    memset(b, 0xA2, PG);
    ck("second write", !all(b, 0xA2) && !all(a, 0x10), b[0], 0xA2);
    /* the locked writes, the page that is private already last */
    char f[MAX_PATH];
    GetTempPathA(sizeof f - 20, f);
    strcat(f, "cowview.bin");
    hf = CreateFileA(f, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
    for (int i = 0; i < PG; i++)
        want[i] = 0xC0 ^ i;
    ck("file", WriteFile(hf, want, PG, &n, NULL) && n == PG, GetLastError(), 0);
    CloseHandle(hf);
    hf = CreateFileA(f, GENERIC_READ, 0, NULL, OPEN_EXISTING, FILE_FLAG_NO_BUFFERING, NULL);
    ck("file unbuffered", hf != INVALID_HANDLE_VALUE, GetLastError(), 0);
    unsigned char *v = VirtualAlloc(NULL, PG, MEM_COMMIT, PAGE_READWRITE);
    readinto("private memory", v);
    data_page[0] = 2;
    readinto("written page of an image", data_page);
    readinto("page not written yet", b + 3 * PG);
    ck("section unchanged", !all(a + 3 * PG, 0x13), a[3 * PG], 0x13);
    readinto("page only read so far", (o = b[4 * PG], b + 4 * PG));
    ck("section unchanged", !all(a + 4 * PG, 0x14), a[4 * PG], 0x14);
    say("[VIEWPROT] copy: so far %d failed; now the copied page\n", bad);
    Sleep(500);
    readinto("copied page", b + PG);
    ck("section unchanged", !all(a + PG, 0x11), a[PG], 0x11);
    ck("protection", prot(b + PG) == PAGE_READWRITE, prot(b + PG), PAGE_READWRITE);
    readinto("copied page again", b + PG);
    ck("section unchanged", !all(a + PG, 0x11), a[PG], 0x11);
    UnmapViewOfFile(b);
    UnmapViewOfFile(a);
    CloseHandle(s);
    CloseHandle(hf);
    DeleteFileA(f);
end:
    say("[VIEWPROT] copy: end, %d failed\n", bad);
    return bad;
}
