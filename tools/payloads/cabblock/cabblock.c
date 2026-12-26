/* cabblock: cabinet.dll packs data that can't be compressed (and some that can) with MSZIP. No
 * block may be larger than 32768 + 12 bytes, or Windows refuses the cabinet. Blocks that are one
 * stored piece are also compared with the files, and FDI unpacks the cabinet again. Run on Windows beside our cabinet.dll, with any
 * argument, it leaves the files and cabblock.cab for expand.exe.
 * Verdict: "[CABBLOCK] done VERDICT=PASS|FAIL". */
#include <windows.h>
#include <fci.h>
#include <fdi.h>
#include <fcntl.h>
#include <io.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define CAB "cabblock.cab"
#define LIMIT (32768 + 12)

static int failures;

static void say(const char *fmt, ...)
{
    char line[300];
    int n = sprintf(line, "[CABBLOCK] ");
    va_list ap;
    va_start(ap, fmt);
    _vsnprintf(line + n, sizeof line - n - 1, fmt, ap);
    line[sizeof line - 1] = 0;
    va_end(ap);
    OutputDebugStringA(line);
    printf("%s", line);
    fflush(stdout);
}

/* Kinds: 0 noise, 1 zeros, 2 text, 3 noise whose blocks end in 0, 2, 4... zeros, so that deflate
 * makes them larger than a stored block at first and smaller later. Sizes around one block. */
static const struct { char *name; unsigned size; int kind; } files[] = {
    { "mixed.bin", 40 * 32768, 3 }, { "noise.bin", 700000, 0 }, { "zeros.bin", 300000, 1 }, { "text.bin", 500000, 2 },
    { "one.bin", 1, 0 }, { "block.bin", 32768, 0 }, { "more.bin", 32769, 0 }, { "empty.bin", 0, 0 },
};
#define COUNT (sizeof files / sizeof *files)

static BYTE *content(unsigned i)
{
    BYTE *p = malloc(files[i].size + 1);
    unsigned long long x = 0x9E3779B97F4A7C15ull + i;
    unsigned at;
    for (at = 0; at < files[i].size; at++) {
        x ^= x >> 12; x ^= x << 25; x ^= x >> 27;
        p[at] = files[i].kind == 0 || (files[i].kind == 3 && at % 32768 < 32768 - at / 32768 * 2) ? (BYTE)((x * 0x2545F4914F6CDD1Dull) >> 56) : files[i].kind != 2 ? 0 : "the cat sat on a mat, "[(at + (x >> 60)) % 22];
    }
    return p;
}

static FNFCIFILEPLACED(placed) { return 0; }
static FNFCIALLOC(mem_alloc) { return malloc(cb); }
static FNFCIFREE(mem_free) { free(memory); }
static FNFCIOPEN(fci_open) { return _open(pszFile, oflag | _O_BINARY, pmode); }
static FNFCIREAD(fci_read) { return _read(hf, memory, cb); }
static FNFCIWRITE(fci_write) { return _write(hf, memory, cb); }
static FNFCICLOSE(fci_close) { return _close(hf); }
static FNFCISEEK(fci_seek) { return _lseek(hf, dist, seektype); }
static FNFCIDELETE(fci_delete) { return remove(pszFile); }
static FNFCIGETTEMPFILE(fci_temp) { static int n; sprintf(pszTempName, "cabblk%d.tmp", n++); return TRUE; }
static FNFCIGETNEXTCABINET(fci_next) { return FALSE; }
static FNFCISTATUS(fci_status) { return 0; }
static FNFCIGETOPENINFO(fci_info) { *pdate = 0x5b9a; *ptime = 0; *pattribs = 0x20; return _open(pszName, _O_RDONLY | _O_BINARY); }

static FNALLOC(fdi_alloc) { return malloc(cb); }
static FNFREE(fdi_free) { free(pv); }
static FNOPEN(fdi_open) { return _open(pszFile, oflag | _O_BINARY, pmode); }
static FNREAD(fdi_read) { return _read(hf, pv, cb); }
static FNWRITE(fdi_write) { return _write(hf, pv, cb); }
static FNCLOSE(fdi_close) { return _close(hf); }
static FNSEEK(fdi_seek) { return _lseek(hf, dist, seektype); }
static int user_mark;
/* On 64 bits our notification is packed to 4 bytes and Windows' is not (see the roadmap), so find
 * pv, which holds &user_mark, and take the name three pointers before it and hf one after it. */
static FNFDINOTIFY(fdi_notify)
{
    void *mark = &user_mark;
    char *name, out[64];
    INT_PTR file;
    unsigned pv = 4 + 3 * sizeof(void *);
    if (fdint != fdintCOPY_FILE && fdint != fdintCLOSE_FILE_INFO) return 0;
    if (memcmp((char *)pfdin + pv, &mark, sizeof mark)) pv += 4;
    if (memcmp((char *)pfdin + pv, &mark, sizeof mark)) { say("FAIL: no pv in the notification\n"); failures++; return -1; }
    memcpy(&name, (char *)pfdin + pv - 3 * sizeof(void *), sizeof name);
    memcpy(&file, (char *)pfdin + pv + sizeof(void *), sizeof file);
    if (fdint == fdintCLOSE_FILE_INFO) { _close(file); return TRUE; }
    _snprintf(out, sizeof out, "%s.out", name);
    out[sizeof out - 1] = 0;
    return _open(out, _O_CREAT | _O_TRUNC | _O_RDWR | _O_BINARY, 0600);
}

static BYTE *load(const char *name, unsigned *size)
{
    FILE *f = fopen(name, "rb");
    BYTE *p;
    *size = 0;
    if (!f) return NULL;
    fseek(f, 0, SEEK_END); *size = ftell(f); rewind(f);
    p = malloc(*size + 1);
    fread(p, 1, *size, f);
    fclose(f);
    return p;
}

static BOOL pack(HMODULE dll)
{
    HFCI (__cdecl *create)(PERF, PFNFCIFILEPLACED, PFNFCIALLOC, PFNFCIFREE, PFNFCIOPEN, PFNFCIREAD, PFNFCIWRITE, PFNFCICLOSE, PFNFCISEEK, PFNFCIDELETE, PFNFCIGETTEMPFILE, PCCAB, void *) = (void *)GetProcAddress(dll, "FCICreate");
    BOOL (__cdecl *add)(HFCI, LPSTR, LPSTR, BOOL, PFNFCIGETNEXTCABINET, PFNFCISTATUS, PFNFCIGETOPENINFO, TCOMP) = (void *)GetProcAddress(dll, "FCIAddFile");
    BOOL (__cdecl *flush)(HFCI, BOOL, PFNFCIGETNEXTCABINET, PFNFCISTATUS) = (void *)GetProcAddress(dll, "FCIFlushCabinet");
    BOOL (__cdecl *destroy)(HFCI) = (void *)GetProcAddress(dll, "FCIDestroy");
    ERF err = { 0 };
    CCAB cab = { 0 };
    HFCI h;
    unsigned i;
    BOOL ok = TRUE;

    cab.cb = cab.cbFolderThresh = 0x7fffffff;
    strcpy(cab.szCab, CAB);
    strcpy(cab.szCabPath, ".\\");
    h = create(&err, placed, mem_alloc, mem_free, fci_open, fci_read, fci_write, fci_close, fci_seek, fci_delete, fci_temp, &cab, NULL);
    if (!h) return FALSE;
    for (i = 0; ok && i < COUNT; i++) ok = add(h, files[i].name, files[i].name, FALSE, fci_next, fci_status, fci_info, tcompTYPE_MSZIP);
    ok = ok && flush(h, FALSE, fci_next, fci_status);
    if (!ok) say("FAIL: FCI error %d\n", err.erfOper);
    destroy(h);
    return ok;
}

static void check_blocks(const BYTE *source)
{
    unsigned size, at, n, i, packed, plain, largest = 0, stored = 0, wrong = 0;
    BYTE *cab = load(CAB, &size);
    if (!cab || size < 44) { say("FAIL: no cabinet\n"); failures++; return; }
    at = *(DWORD *)(cab + 36); /* the only folder's first block and number of blocks */
    n = *(WORD *)(cab + 40);
    for (i = 0; i < n && at + 8 <= size; i++) {
        const BYTE *b = cab + at + 8;
        packed = *(WORD *)(cab + at + 4);
        plain = *(WORD *)(cab + at + 6);
        if (at + 8 + packed > size) break;
        if (packed == plain + 7 && b[2] == 1) { /* CK, final stored block, length, its complement */
            stored++;
            if (*(WORD *)(b + 3) != plain || *(WORD *)(b + 5) != (WORD)~plain || memcmp(b + 7, source, plain)) wrong++;
        }
        source += plain;
        if (packed > largest) largest = packed;
        at += 8 + packed;
    }
    say("%s: %u blocks, the largest has %u bytes, the limit is %u\n", i == n && largest <= LIMIT ? "ok" : "FAIL", n, largest, LIMIT);
    say("%s: %u stored blocks, %u wrong\n", stored && !wrong ? "ok" : "FAIL", stored, wrong);
    if (i != n || largest > LIMIT || !stored || wrong) failures++;
    free(cab);
}

static void unpack(HMODULE dll)
{
    HFDI (__cdecl *create)(PFNALLOC, PFNFREE, PFNOPEN, PFNREAD, PFNWRITE, PFNCLOSE, PFNSEEK, int, PERF) = (void *)GetProcAddress(dll, "FDICreate");
    BOOL (__cdecl *copy)(HFDI, char *, char *, int, PFNFDINOTIFY, PFNFDIDECRYPT, void *) = (void *)GetProcAddress(dll, "FDICopy");
    BOOL (__cdecl *destroy)(HFDI) = (void *)GetProcAddress(dll, "FDIDestroy");
    ERF err = { 0 };
    unsigned i, size, wrong = 0;
    HFDI h = create(fdi_alloc, fdi_free, fdi_open, fdi_read, fdi_write, fdi_close, fdi_seek, cpuUNKNOWN, &err);
    if (!h || !copy(h, CAB, ".\\", 0, fdi_notify, NULL, &user_mark)) { say("FAIL: FDI error %d\n", err.erfOper); failures++; }
    if (h) destroy(h);
    for (i = 0; i < COUNT; i++) {
        char name[64];
        BYTE *got, *want = content(i);
        sprintf(name, "%s.out", files[i].name);
        got = load(name, &size);
        if (!got || size != files[i].size || memcmp(got, want, size)) { say("FAIL: %s came back different\n", files[i].name); wrong++; }
        free(got); free(want);
        remove(name);
    }
    if (!wrong) say("ok: FDI unpacked %u files right\n", (unsigned)COUNT);
    failures += wrong;
}

int main(int argc, char **argv)
{
    char dir[MAX_PATH];
    HMODULE dll;
    BYTE *all, *end;
    unsigned i, total = 0;

    /* The live CD's %TEMP% is on the CD; the smoke test attaches a disk with C:\TEMP. */
    if (argc < 2 && !SetCurrentDirectoryA("C:\\TEMP") && GetTempPathA(sizeof dir, dir)) SetCurrentDirectoryA(dir);
    dll = LoadLibraryA(argc < 2 ? "cabinet.dll" : ".\\cabinet.dll");
    if (!dll) { say("done VERDICT=FAIL no cabinet.dll\n"); return 1; }
    for (i = 0; i < COUNT; i++) total += files[i].size;
    all = end = malloc(total);
    for (i = 0; i < COUNT; i++) {
        FILE *f = fopen(files[i].name, "wb");
        BYTE *p = content(i);
        if (!f || fwrite(p, 1, files[i].size, f) != files[i].size || fclose(f)) { say("done VERDICT=FAIL cannot write %s\n", files[i].name); return 1; }
        memcpy(end, p, files[i].size);
        end += files[i].size;
        free(p);
    }
    if (pack(dll)) { check_blocks(all); unpack(dll); } else failures++;
    if (argc < 2) {
        for (i = 0; i < COUNT; i++) remove(files[i].name);
        remove(CAB);
    }
    say("done VERDICT=%s failures=%d\n", failures ? "FAIL" : "PASS", failures);
    return failures != 0;
}
