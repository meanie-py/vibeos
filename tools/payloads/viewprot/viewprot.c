/*
 * viewprot: protection of views of page-file sections, against Windows 11's answers (win11.inc).
 * Every kind of view gets every new protection, untouched, read and copied; ranges, views in
 * another process, sections whose pages are committed later, and what a view may be mapped as.
 * cowview.c then checks what a copied page holds and what a read from disk into one does.
 *
 * `viewprot-amd64.exe rows` on Windows prints win11.inc.
 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h>
#define PG 4096
int cow_test(void);
static const char *const WANT[] = {
#include "win11.inc"
};
#define NWANT (sizeof WANT / sizeof *WANT - 1)
static int rows, bad, first_bad = -1, print_rows;
static char line[600];
static void out(const char *s) { OutputDebugStringA(s); }
/* Collects text up to a newline, then compares that line with Windows' */
static void say(const char *f, ...) {
    size_t have = strlen(line);
    va_list a;
    va_start(a, f);
    vsnprintf(line + have, sizeof line - have, f, a);
    va_end(a);
    char *e = strchr(line, '\n');
    if (!e)
        return;
    *e = 0;
    if (print_rows)
        printf("    \"%s\",\n", line);
    else {
        const char *want = rows < NWANT ? WANT[rows] : "(nothing)";
        char b[1400];
        if (strcmp(line, want)) {
            bad++;
            if (first_bad < 0)
                first_bad = rows;
            snprintf(b, sizeof b, "[VIEWPROT] row %d\n  got  %s\n  want %s\n", rows, line, want);
            out(b);
        }
    }
    rows++;
    line[0] = 0;
}
static DWORD P[] = {PAGE_NOACCESS,
                    PAGE_READONLY,
                    PAGE_READWRITE,
                    PAGE_WRITECOPY,
                    PAGE_EXECUTE,
                    PAGE_EXECUTE_READ,
                    PAGE_EXECUTE_READWRITE,
                    PAGE_EXECUTE_WRITECOPY,
                    PAGE_READONLY | PAGE_GUARD,
                    PAGE_READWRITE | PAGE_GUARD,
                    PAGE_READWRITE | PAGE_NOCACHE};
#define NP (sizeof P / sizeof *P)
static MEMORY_BASIC_INFORMATION q(void *p) {
    MEMORY_BASIC_INFORMATION m = {0};
    VirtualQuery(p, &m, sizeof m);
    return m;
}
static DWORD code;
static int flt(DWORD c) {
    code = c;
    return EXCEPTION_EXECUTE_HANDLER;
}
static __declspec(noinline) void rd(volatile unsigned char *p) { (void)*p; }
static __declspec(noinline) void wr(volatile unsigned char *p, unsigned char c) { *p = c; }
static const char *acc(volatile unsigned char *p) {
    static char r[80];
    DWORD a = 0, b = 0, c = 0;
    __try {
        rd(p);
    } __except (flt(GetExceptionCode())) {
        a = code;
    }
    __try {
        wr(p + 1, 7);
    } __except (flt(GetExceptionCode())) {
        b = code;
    }
    __try {
        ((void (*)(void))(p + 16))();
    } __except (flt(GetExceptionCode())) {
        c = code;
    }
    sprintf(r, "r%lx w%lx x%lx", a & 0xffff, b & 0xffff, c & 0xffff);
    return r;
}
#ifdef __aarch64__
static unsigned char ret[] = {0xc0, 0x03, 0x5f, 0xd6};
#else
static unsigned char ret[] = {0xc3};
#endif
static void every_protection(void) {
    static struct {
        const char *n;
        DWORD sec, map;
    } V[] = {{"RW sec, read", PAGE_READWRITE, FILE_MAP_READ},
             {"RW sec, write", PAGE_READWRITE, FILE_MAP_WRITE},
             {"RW sec, copy", PAGE_READWRITE, FILE_MAP_COPY},
             {"RO sec, read", PAGE_READONLY, FILE_MAP_READ},
             {"RO sec, copy", PAGE_READONLY, FILE_MAP_COPY},
             {"ERW sec, read", PAGE_EXECUTE_READWRITE, FILE_MAP_READ},
             {"ERW sec, write", PAGE_EXECUTE_READWRITE, FILE_MAP_WRITE},
             {"ERW sec, copy", PAGE_EXECUTE_READWRITE, FILE_MAP_COPY},
             {"ERW sec, read+x", PAGE_EXECUTE_READWRITE, FILE_MAP_READ | FILE_MAP_EXECUTE},
             {"ERW sec, write+x", PAGE_EXECUTE_READWRITE, FILE_MAP_WRITE | FILE_MAP_EXECUTE},
             {"ERW sec, copy+x", PAGE_EXECUTE_READWRITE, FILE_MAP_COPY | FILE_MAP_EXECUTE}};
    DWORD o, e;
    for (int i = 0; i < sizeof V / sizeof *V; i++)
        for (int touched = 0; touched < 3; touched++) {
            int copy = (V[i].map & 0xff) == FILE_MAP_COPY;
            if (touched == 2 && !copy)
                continue;
            for (int k = 0; k < NP; k++) {
                HANDLE s = CreateFileMappingA(INVALID_HANDLE_VALUE, NULL, V[i].sec, 0, 4 * PG, NULL);
                unsigned char *f =
                    V[i].sec == PAGE_READONLY ? NULL : MapViewOfFile(s, FILE_MAP_WRITE, 0, 0, 0);
                if (f)
                    memcpy(f + 16, ret, sizeof ret);
                unsigned char *v = MapViewOfFile(s, V[i].map, 0, 0, 0);
                if (!v) {
                    say("%s: no view %lu\n", V[i].n, GetLastError());
                    CloseHandle(s);
                    break;
                }
                if (touched == 1)
                    (void)*(volatile unsigned char *)v;
                if (touched == 2)
                    v[1] = 7;
                DWORD before = q(v).Protect;
                o = 0xAAAA;
                SetLastError(0);
                BOOL ok = VirtualProtect(v, PG, P[k], &o);
                e = ok ? 0 : GetLastError();
                MEMORY_BASIC_INFORMATION m = q(v), n = q(v + PG);
                DWORD oth = f ? q(f).Protect : 0;
                char ac[80];
                strcpy(ac, acc(v));
                DWORD end = q(v).Protect;
                say("%-17s %s %3lx -> %3lx: %s e%lu old %lx now %lx size %x alloc %lx next %lx other %lx | "
                    "%s | then %lx\n",
                    V[i].n,
                    touched == 2 ? "written"
                    : touched    ? "read   "
                                 : "fresh  ",
                    before, P[k], ok ? "ok" : "NO", e, o, m.Protect, (unsigned)m.RegionSize / PG,
                    m.AllocationProtect, n.Protect, oth, ac, end);
                UnmapViewOfFile(v);
                if (f)
                    UnmapViewOfFile(f);
                CloseHandle(s);
            }
        }
    /* several pages with different protections; a range that ends outside; back and forth */
    HANDLE s = CreateFileMappingA(INVALID_HANDLE_VALUE, NULL, PAGE_EXECUTE_READWRITE, 0, 8 * PG, NULL);
    unsigned char *v = MapViewOfFile(s, FILE_MAP_WRITE | FILE_MAP_EXECUTE, 0, 0, 0),
                  *w = MapViewOfFile(s, FILE_MAP_WRITE, 0, 0, 0);
    memset(w, 0x5A, 8 * PG);
    BOOL ok;
#define T(what, addr, len, prot)                                                                             \
    o = 0xAAAA;                                                                                              \
    SetLastError(0);                                                                                         \
    ok = VirtualProtect(addr, len, prot, &o);                                                                \
    e = ok ? 0 : GetLastError();                                                                             \
    say("%s: %s e%lu old %lx, pages", what, ok ? "ok" : "NO", e, o);                                         \
    for (int i = 0; i < 8; i++)                                                                              \
        say(" %lx", q(v + i * PG).Protect);                                                                  \
    say(", byte %x, other view %lx\n", (unsigned)w[2 * PG], q(w).Protect);
    T("page 2 read-only", v + 2 * PG, PG, PAGE_READONLY)
    T("pages 1-3 execute-read", v + PG, 3 * PG, PAGE_EXECUTE_READ)
        T("pages 2-3 read-write", v + 2 * PG, 2 * PG, PAGE_READWRITE)
            T("one byte over an edge", v + 5 * PG - 1, 2, PAGE_READONLY)
                T("past the end", v + 7 * PG, 2 * PG, PAGE_READONLY)
                    T("all no access", v, 8 * PG, PAGE_NOACCESS)
                        T("all read-write", v, 8 * PG, PAGE_READWRITE) T("invalid 0", v, PG, 0)
                            T("invalid 6", v, PG, 6) T("copy on a shared view", v, PG, PAGE_WRITECOPY) ok = 1;
    __try {
        for (int i = 0; i < 8 * PG; i++) {
            rd(v + i);
            if (v[i] != 0x5A)
                ok = 0;
        }
    } __except (1) {
        ok = 0;
    }
    say("content kept %d\n", ok);
    T("page 0 write-copy again", v, PG, PAGE_WRITECOPY) __try { wr(v, 1); }
    __except (1) {
        say("write to it failed\n");
    }
    say("after a write: protection %lx, other view's byte %x\n", q(v).Protect, w[0]);
    T("the copied page read-only", v, PG, PAGE_READONLY)
    T("the copied page read-write", v, PG, PAGE_READWRITE)
        T("the copied page write-copy", v, PG, PAGE_WRITECOPY)
            T("the copied page no access", v, PG, PAGE_NOACCESS)
                T("the copied page write-copy again", v, PG, PAGE_WRITECOPY) __try {
        rd(v);
        say("copied page holds %x\n", v[0]);
    }
    __except (1) {
        say("copied page not readable\n");
    }
}

typedef LONG(NTAPI *MV)(HANDLE, HANDLE, PVOID *, ULONG_PTR, SIZE_T, PLARGE_INTEGER, SIZE_T *, DWORD, ULONG,
                        ULONG);

/* The statuses themselves, and a view in another process */
typedef LONG(NTAPI *PROTECT_FN)(HANDLE, PVOID *, SIZE_T *, ULONG, PULONG);
static PROTECT_FN np;
static MEMORY_BASIC_INFORMATION qx(HANDLE h, void *p) {
    MEMORY_BASIC_INFORMATION m = {0};
    VirtualQueryEx(h, p, &m, sizeof m);
    return m;
}
static void t(const char *w, HANDLE h, char *p, SIZE_T n, ULONG prot) {
    PVOID b = p;
    ULONG o = 0xAAAA;
    SIZE_T z = n;
    LONG s = np(h, &b, &z, prot, &o);
    MEMORY_BASIC_INFORMATION m = qx(h, (void *)((ULONG_PTR)p & ~4095ull));
    say("%s, %lx: st %08lx old %lx base %+lld size %llx | now %lx state %lx region %llx\n", w, prot, s, o,
        (long long)((char *)b - p), (unsigned long long)z, m.Protect, m.State,
        (unsigned long long)m.RegionSize);
}
static void statuses(void) {
    np = (PROTECT_FN)GetProcAddress(GetModuleHandleA("ntdll"), "NtProtectVirtualMemory");
    HANDLE me = GetCurrentProcess();
    HANDLE s = CreateFileMappingA(INVALID_HANDLE_VALUE, NULL, PAGE_EXECUTE_READWRITE, 0, 8 * PG, NULL);
    char *r = MapViewOfFile(s, FILE_MAP_READ, 0, 0, 0), *w = MapViewOfFile(s, FILE_MAP_WRITE, 0, 0, 0),
         *k = MapViewOfFile(s, FILE_MAP_COPY, 0, 0, 0);
    t("read view", me, r, PG, PAGE_READWRITE);
    t("read view", me, r, PG, PAGE_EXECUTE_READ);
    t("write view", me, w, PG, PAGE_EXECUTE_READ);
    t("copy view", me, k, PG, PAGE_READWRITE);
    t("write view", me, w, PG, PAGE_READWRITE | PAGE_NOCACHE);
    t("write view", me, w, PG, PAGE_READWRITE | PAGE_WRITECOMBINE);
    t("write view", me, w, PG, 0);
    t("write view", me, w, PG, 6);
    t("write view, noaccess+guard", me, w, PG, PAGE_NOACCESS | PAGE_GUARD);
    t("write view past the end", me, w + 7 * PG, 2 * PG, PAGE_READONLY);
    t("write view, one byte", me, w + 100, 1, PAGE_READONLY);
    t("write view, copy|guard", me, w + PG, PG, PAGE_WRITECOPY | PAGE_GUARD);
    HANDLE z = CreateFileMappingA(INVALID_HANDLE_VALUE, NULL, PAGE_READWRITE | SEC_RESERVE, 0, 8 * PG, NULL);
    char *e = MapViewOfFile(z, FILE_MAP_WRITE, 0, 0, 0), *e2 = MapViewOfFile(z, FILE_MAP_WRITE, 0, 0, 0);
    t("reserved section", me, e, PG, PAGE_READONLY);
    say("commit pages 0-1 read-only: %d\n", VirtualAlloc(e, 2 * PG, MEM_COMMIT, PAGE_READONLY) != 0);
    t("committed page", me, e, PG, PAGE_READWRITE);
    t("committed page in the other view", me, e2, PG, PAGE_READONLY);
    t("committed and reserved", me, e + PG, 2 * PG, PAGE_READONLY);
    say("page 1 now %lx\n", qx(me, e + PG).Protect);
    char *p = VirtualAlloc(NULL, 4 * PG, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    t("private memory, write-copy", me, p, PG, PAGE_WRITECOPY);
    STARTUPINFOA si = {sizeof si};
    PROCESS_INFORMATION pi;
    char cmd[600];
    GetModuleFileNameA(NULL, cmd + 1, 500);
    cmd[0] = '"';
    strcat(cmd, "\" child");
    CreateProcessA(NULL, cmd, NULL, NULL, 0, CREATE_NO_WINDOW, NULL, NULL, &si, &pi);
    Sleep(500);
    MV mv = (MV)GetProcAddress(GetModuleHandleA("ntdll"), "NtMapViewOfSection");
    PVOID rb = 0;
    SIZE_T rz = 0;
    LONG st = mv(s, pi.hProcess, &rb, 0, 0, NULL, &rz, 2, 0, PAGE_READWRITE);
    say("map in the child %08lx\n", st);
    t("other process", pi.hProcess, rb, 2 * PG, PAGE_READONLY);
    t("other process", pi.hProcess, rb, PG, PAGE_WRITECOPY);
    char by = 9;
    SIZE_T n;
    say("write to its write-copy page %d", WriteProcessMemory(pi.hProcess, rb, &by, 1, &n));
    say(", then %lx, my view %x\n", qx(pi.hProcess, rb).Protect, w[0] & 255);
    TerminateProcess(pi.hProcess, 0);
    CloseHandle(pi.hThread);
    CloseHandle(pi.hProcess);
}

/* Pages committed through a view get the protection asked for, in that view */
typedef LONG(NTAPI *NA)(HANDLE, PVOID *, ULONG_PTR, SIZE_T *, ULONG, ULONG);
static NA na;
static DWORD committed(void *p) {
    MEMORY_BASIC_INFORMATION m = q(p);
    return m.State == MEM_COMMIT ? m.Protect : 0;
}
static void commit(const char *w, char *p, SIZE_T n, ULONG prot) {
    PVOID b = p;
    SIZE_T z = n;
    LONG s = na(GetCurrentProcess(), &b, 0, &z, MEM_COMMIT, prot);
    say("commit: %s, %lx: st %08lx | now %lx %lx\n", w, prot, s, committed(p), committed(p + PG));
}
static void commits(void) {
    na = (NA)GetProcAddress(GetModuleHandleA("ntdll"), "NtAllocateVirtualMemory");
    HANDLE z = CreateFileMappingA(INVALID_HANDLE_VALUE, NULL, PAGE_READWRITE | SEC_RESERVE, 0, 16 * PG, NULL);
    char *w = MapViewOfFile(z, FILE_MAP_WRITE, 0, 0, 0), *w2 = MapViewOfFile(z, FILE_MAP_WRITE, 0, 0, 0),
         *r = MapViewOfFile(z, FILE_MAP_READ, 0, 0, 0), *k = MapViewOfFile(z, FILE_MAP_COPY, 0, 0, 0);
    commit("write view", w, PG, PAGE_READONLY);
    say("commit: other views: %lx %lx %lx\n", committed(w2), committed(r), committed(k));
    commit("again", w, PG, PAGE_READWRITE);
    commit("again with the next", w, 2 * PG, PAGE_READONLY);
    commit("committed elsewhere", w2, PG, PAGE_READONLY);
    commit("write view, none", w + 3 * PG, PG, PAGE_NOACCESS);
    commit("write view, guard", w + 4 * PG, PG, PAGE_READWRITE | PAGE_GUARD);
    commit("write view, write-copy", w + 5 * PG, PG, PAGE_WRITECOPY);
    commit("write view, execute", w + 6 * PG, PG, PAGE_EXECUTE_READ);
    commit("read view", r + 8 * PG, PG, PAGE_READWRITE);
    say("commit: write view of that page %lx\n", committed(w + 8 * PG));
    commit("read view", r + 9 * PG, PG, PAGE_READONLY);
    commit("copy view", k + 10 * PG, PG, PAGE_READWRITE);
    commit("copy view", k + 11 * PG, PG, PAGE_WRITECOPY);
    commit("copy view", k + 12 * PG, PG, PAGE_READONLY);
    say("commit: write view of these pages %lx %lx %lx %lx\n", committed(w + 9 * PG), committed(w + 10 * PG),
        committed(w + 11 * PG), committed(w + 12 * PG));
    commit("write view, nocache", w + 13 * PG, PG, PAGE_READWRITE | PAGE_NOCACHE);
}

/* The first read in a copy view: the page becomes private only if the section can't be written, no
 * matter what it was committed as, and a page that isn't committed can't be read. */
static void first_reads(void) {
    static const ULONG sections[] = {PAGE_READONLY, PAGE_WRITECOPY, PAGE_READWRITE, PAGE_EXECUTE_READ,
                                     PAGE_EXECUTE_READWRITE};
    for (int i = 0; i < 5; i++) {
        HANDLE z = CreateFileMappingA(INVALID_HANDLE_VALUE, NULL, sections[i] | SEC_RESERVE, 0, 8 * PG, NULL);
        char *k = MapViewOfFile(z, FILE_MAP_COPY, 0, 0, 0), *r = MapViewOfFile(z, FILE_MAP_READ, 0, 0, 0);
        say("first read, section %lx:", sections[i]);
        for (int j = 0; k && r && j < 5; j++) {
            /* page 0 isn't committed */
            char *p = k + j * PG;
            if (j)
                VirtualAlloc((j & 1 ? k : r) + j * PG, PG, MEM_COMMIT, j < 3 ? PAGE_READONLY : PAGE_WRITECOPY);
            code = 0;
            __try {
                rd((void *)p);
            } __except (flt(GetExceptionCode())) {
            }
            say(" %lx/%lx", code, committed(p));
        }
        say("\n");
    }
}

/* Written private memory gets a protection, is accessed, and gets read-write back */
static void private_pages(void) {
    static const ULONG p[] = {PAGE_NOACCESS, PAGE_READONLY, PAGE_EXECUTE, PAGE_EXECUTE_READ, PAGE_READONLY | PAGE_GUARD,
                              PAGE_READWRITE | PAGE_GUARD, PAGE_EXECUTE_READ | PAGE_GUARD};
    for (int i = 0; i < 7; i++) {
        unsigned char *m = VirtualAlloc(NULL, PG, MEM_COMMIT, PAGE_READWRITE);
        DWORD o = 0, o2 = 0;
        memcpy(m + 16, ret, sizeof ret);
        VirtualProtect(m, PG, p[i], &o);
        say("private page %lx: %s", p[i], acc(m));
        say(" | now %lx", q(m).Protect);
        VirtualProtect(m, PG, PAGE_READWRITE, &o2);
        m[1] = 5;
        say(" | back: old %lx now %lx byte %x\n", o2, q(m).Protect, m[1]);
        VirtualFree(m, 0, MEM_RELEASE);
    }
}

/* WriteProcessMemory to a page of each protection: a view, private memory, and this program's code */
static void write_one(const char *w, ULONG prot, void *p) {
    char x = 9;
    SIZE_T n = 77;
    SetLastError(0);
    BOOL ok = WriteProcessMemory(GetCurrentProcess(), p, &x, 1, &n);
    say("write to %s %lx: %d e%lu n %d then %lx\n", w, prot, ok, GetLastError(), (int)n, q(p).Protect);
}
static __declspec(noinline) int patched(void) { return 1; }
static void writes(void) {
    static const ULONG p[] = {PAGE_NOACCESS,     PAGE_READONLY,          PAGE_READWRITE,         PAGE_WRITECOPY,
                              PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE, PAGE_EXECUTE_WRITECOPY, PAGE_READONLY | PAGE_GUARD};
    DWORD o;
    HANDLE s = CreateFileMappingA(INVALID_HANDLE_VALUE, NULL, PAGE_EXECUTE_READWRITE, 0, PG, NULL);
    for (int i = 0; i < 8; i++) {
        char *v = MapViewOfFile(s, FILE_MAP_COPY | FILE_MAP_EXECUTE, 0, 0, 0);
        if (VirtualProtect(v, PG, p[i], &o))
            write_one("a view", p[i], v);
        char *m = VirtualAlloc(NULL, PG, MEM_COMMIT, PAGE_READWRITE);
        if (VirtualProtect(m, PG, p[i], &o))
            write_one("private memory", p[i], m);
    }
    write_one("code", q((void *)patched).Protect, (void *)patched);
}

static void mappings(void) {
    static const ULONG p[] = {1, 2, 4, 8, 0x10, 0x20, 0x40, 0x80};
    MV mv = (MV)GetProcAddress(GetModuleHandleA("ntdll"), "NtMapViewOfSection");
    for (int i = 0; i < 8; i++) {
        HANDLE s = CreateFileMappingA(INVALID_HANDLE_VALUE, NULL, p[i], 0, 4096, NULL);
        say("map section %lx: %s", p[i], s ? "" : "none");
        if (s)
            for (int j = 0; j < 8; j++) {
                PVOID b = 0;
                SIZE_T z = 0;
                LONG st = mv(s, GetCurrentProcess(), &b, 0, 0, NULL, &z, 2, 0, p[j]);
                say(" %lx=%s", p[j], st ? "no" : "ok");
            }
        say("\n");
    }
}

int main(int c, char **v) {
    char b[200];
    if (c > 1 && !strcmp(v[1], "child")) {
        Sleep(20000);
        return 0;
    }
    print_rows = c > 1 && !strcmp(v[1], "rows");
    out("[VIEWPROT] start\n");
    every_protection();
    statuses();
    commits();
    mappings();
    first_reads();
    private_pages();
    writes();
    if (print_rows)
        return 0;
    if (rows != NWANT) {
        bad++;
        snprintf(b, sizeof b, "[VIEWPROT] %d rows, want %d\n", rows, (int)NWANT);
        out(b);
    }
    int cow = cow_test();
    snprintf(b, sizeof b, "[VIEWPROT] done %s rows=%d differ=%d first=%d copy=%d\n", bad || cow ? "FAIL" : "PASS",
             rows, bad, first_bad, cow);
    out(b);
    return bad || cow;
}
