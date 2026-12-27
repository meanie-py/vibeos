/* cowpages: a write to a copy-on-write view stays private to the view, and changes the protection of
 * exactly the page written to. Views of a file, and pages of this program's own image. */
#include <stdio.h>
#include <windows.h>
#define PG 4096
static int bad, n;
static void say(const char *f, ...) {
    char b[400];
    va_list a;
    va_start(a, f);
    vsnprintf(b, sizeof b, f, a);
    va_end(a);
    OutputDebugStringA(b);
}
static void is(const char *w, unsigned long got, unsigned long want) {
    n++;
    bad += got != want;
    say("[COWPAGES] %s %s: %lx%s", got == want ? "ok  " : "FAIL", w, got, got == want ? "\n" : "");
    if (got != want)
        say(", want %lx\n", want);
}
static DWORD prot(void *p) {
    MEMORY_BASIC_INFORMATION m = {0};
    return VirtualQuery(p, &m, sizeof m) ? m.Protect : ~0u;
}
static void put(volatile unsigned char *p, unsigned char c) { *p = c; }
static unsigned char get(volatile unsigned char *p) { return *p; }

#define PAGES 8
#define FILL(p) (0x10 + (p))
static void file_view(ULONG section, DWORD wanted) {
    char dir[MAX_PATH], name[MAX_PATH], t[120];
    static unsigned char b[PG];
    DWORD k;
    if (!GetTempFileNameA("C:\\TEMP", "cow", 0, name)) {
        GetTempPathA(sizeof dir, dir);
        GetTempFileNameA(dir, "cow", 0, name);
    }
    HANDLE f = CreateFileA(name, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
    for (int p = 0; p < PAGES; p++) {
        memset(b, FILL(p), PG);
        WriteFile(f, b, PG, &k, NULL);
    }
    CloseHandle(f);
    f = CreateFileA(name, GENERIC_READ, FILE_SHARE_READ, NULL, OPEN_EXISTING, 0, NULL);
    HANDLE s = CreateFileMappingA(f, NULL, section, 0, 0, NULL);
    unsigned char *c = MapViewOfFile(s, wanted, 0, 0, 0), *r = MapViewOfFile(s, FILE_MAP_READ, 0, 0, 0);
    say("[COWPAGES] file, section %lx, view %lx\n", section, wanted);
    is("both views are there", c && r, 1);
    if (!c || !r)
        return;
    /* pages 0 and 1: not read before; 2 and 3: read before; 4 and 5: the first page's last byte */
    static const int at[] = {0x800, 0x800, PG - 1};
    get(c + 2 * PG), get(c + 3 * PG);
    for (int i = 0; i < 3; i++) {
        unsigned char *a = c + 2 * i * PG, *z = a + PG;
        put(a + at[i], 0xA0 + i);
        sprintf(t, "pair %d: protection of the page written", i);
        is(t, prot(a), PAGE_READWRITE);
        sprintf(t, "pair %d: protection of the page after it", i);
        is(t, prot(z), PAGE_WRITECOPY);
        put(z + 0x10, 0xB0 + i);
        sprintf(t, "pair %d: the view has both writes", i);
        is(t, get(a + at[i]) << 8 | get(z + 0x10), (0xA0 + i) << 8 | (0xB0 + i));
        sprintf(t, "pair %d: the other view has the file's data", i);
        is(t, get(r + 2 * i * PG + at[i]) << 8 | get(r + (2 * i + 1) * PG + 0x10), FILL(2 * i) << 8 | FILL(2 * i + 1));
    }
    UnmapViewOfFile(c);
    UnmapViewOfFile(r);
    CloseHandle(s);
    CloseHandle(f);
    f = CreateFileA(name, GENERIC_READ, FILE_SHARE_READ, NULL, OPEN_EXISTING, 0, NULL);
    int wrong = 0;
    for (int p = 0; p < PAGES; p++) {
        ReadFile(f, b, PG, &k, NULL);
        for (int i = 0; i < PG; i++)
            wrong += b[i] != FILL(p);
    }
    is("bytes of the file that changed", wrong, 0);
    CloseHandle(f);
    DeleteFileA(name);
}

/* Pages of code and of read-only data: 4 per protection. */
#ifdef __aarch64__
#define RET ".fill 4*4*1024,4,0xd65f03c0\n"
#else
#define RET ".fill 4*4*4096,1,0xc3\n"
#endif
__asm__(".section .xpages,\"xr\"\n.p2align 12\n.globl code_pages\ncode_pages:\n" RET
        ".section .rpages,\"dr\"\n.p2align 12\n.globl data_pages\ndata_pages:\n" RET ".text\n");
extern unsigned char code_pages[], data_pages[];
static void image_pages(void) {
    static const ULONG p[] = {PAGE_READWRITE, PAGE_WRITECOPY, PAGE_EXECUTE_READWRITE, PAGE_EXECUTE_WRITECOPY};
    char t[120];
    for (int i = 0; i < 8; i++) {
        unsigned char *a = (i < 4 ? code_pages : data_pages) + i % 4 * 4 * PG, *z = a + PG, x = z[0x100];
        DWORD own = i < 4 ? PAGE_EXECUTE_READ : PAGE_READONLY, o = 0;
        DWORD written = i % 4 < 2 ? PAGE_READWRITE : PAGE_EXECUTE_READWRITE;
        SIZE_T k = 0;
        const char *w = i < 4 ? "code" : "data";
#define IS(what, got, want) (sprintf(t, "image %s, %lx: %s", w, p[i % 4], what), is(t, got, want))
        VirtualProtect(a, PG, p[i % 4], &o);
        IS("old protection", o, own);
        put(a + 0x800, a[0x800]);
        IS("page written", prot(a), written);
        IS("page after it", prot(z), own);
        VirtualProtect(a, PG, o, &o);
        IS("page set back", prot(a), own);
        VirtualProtect(z + 0x100, 16, PAGE_WRITECOPY, &o);
        IS("old protection of the page after it", o, own);
        IS("a write to it", WriteProcessMemory(GetCurrentProcess(), z + 0x100, &x, 1, &k), 1);
        VirtualProtect(z + 0x100, 16, o, &o);
        IS("it set back", prot(z), own);
        IS("third page", prot(z + PG), own);
        if (i < 4)
            ((void (*)(void))(z + 16))();
    }
}

int main(void) {
    say("[COWPAGES] start\n");
    file_view(PAGE_READONLY, FILE_MAP_COPY);
    file_view(PAGE_WRITECOPY, FILE_MAP_COPY);
    image_pages();
    say("[COWPAGES] done %s checks=%d wrong=%d\n", bad ? "FAIL" : "PASS", n, bad);
    return bad;
}
