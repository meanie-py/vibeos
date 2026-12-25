/* Raw reads and writes on the disk that mkdisk.py made, and CRCs of the boot CD.
 * Disk layout: sector 0 = "IDESUM01", ULONG regions; region g = 4 MB at 1 MB + g * 4 MB,
 * every 8 bytes a function of g and the disk offset (mkdisk.py has the same function). */
#include <windows.h>
#include <stdio.h>
#include <stdarg.h>

#define REGION (4u << 20)
#define BASE(g) ((1ull << 20) + (ULONGLONG)(g) * REGION)
#define BIG (1u << 20)
#define COUNT(a) (sizeof(a) / sizeof((a)[0]))

static int failures;

static void say(const char *f, ...)
{
    char b[256];
    va_list a;
    va_start(a, f);
    vsnprintf(b, sizeof b, f, a);
    va_end(a);
    OutputDebugStringA(b);
}

static ULONGLONG word(ULONG g, ULONGLONG off)
{
    ULONGLONG x = off / 8 + ((ULONGLONG)(g + 1) << 40);
    x = (x ^ (x >> 30)) * 0xbf58476d1ce4e5b9ull;
    x = (x ^ (x >> 27)) * 0x94d049bb133111ebull;
    return x ^ (x >> 31);
}

static BOOL io(HANDLE h, BOOL write, ULONGLONG off, void *p, DWORD n)
{
    LARGE_INTEGER o;
    DWORD got = 0;
    BOOL ok;
    o.QuadPart = (LONGLONG)off;
    if (!SetFilePointerEx(h, o, NULL, FILE_BEGIN))
        return FALSE;
    ok = write ? WriteFile(h, p, n, &got, NULL) : ReadFile(h, p, n, &got, NULL);
    if (ok && got == n)
        return TRUE;
    say("[IDESUM] FAIL %s off %I64x len %lx: got %lx error %lu\n", write ? "write" : "read",
        off, n, got, ok ? 0 : GetLastError());
    failures++;
    return FALSE;
}

/* Sizes around the page, the 64 KB PRD entry and the 128 KB command; offsets put the buffer
 * across page boundaries and, for the last ones, off the sector. */
static const DWORD sizes[] = { 512, 1536, 4096, 4608, 65536 - 512, 65536, 65536 + 512, 7 * 512,
                               131072 - 512, 131072, 131072 + 512, 255 * 512, BIG };
static const DWORD starts[] = { 0, 512, 2048, 3584, 4096 - 16, 16, 4 };

/* One pass over a region. `turn` shifts which sizes meet which offsets. */
static BOOL pass(HANDLE h, char *buf, ULONG g, BOOL write, ULONG turn)
{
    ULONG done = 0, i = turn, k;
    while (done < REGION) {
        DWORD n = sizes[i % COUNT(sizes)];
        ULONGLONG off = BASE(g) + done;
        char *p = buf + starts[(i + turn) % COUNT(starts)];
        if (n > REGION - done)
            n = REGION - done;
        if (write)
            for (k = 0; k < n; k += 8) {
                ULONGLONG w = word(g, off + k);
                memcpy(p + k, &w, 8);
            }
        else
            memset(p, 0xEE, n + 16);
        if (!io(h, write, off, p, n))
            return FALSE;
        if (!write) {
            for (k = 0; k < n; k += 8) {
                ULONGLONG w = word(g, off + k), r;
                memcpy(&r, p + k, 8);
                if (r != w) {
                    say("[IDESUM] FAIL data region %lu off %I64x (len %lx, buffer +%lx): %016I64x, not %016I64x\n",
                        g, off + k, n, (ULONG)(p - buf), r, w);
                    failures++;
                    return FALSE;
                }
            }
            for (k = 0; k < 16; k++)
                if ((unsigned char)p[n + k] != 0xEE) {
                    say("[IDESUM] FAIL wrote past the buffer: off %I64x len %lx\n", off, n);
                    failures++;
                    return FALSE;
                }
        }
        done += n;
        i++;
    }
    return TRUE;
}

static ULONG crc(ULONG c, const unsigned char *p, DWORD n)
{
    int b;
    c = ~c;
    while (n--)
        for (c ^= *p++, b = 0; b < 8; b++)
            c = (c >> 1) ^ (0xEDB88320u & (0u - (c & 1)));
    return ~c;
}

/* The same CD range in two ways; mkdisk.py compares the CRC with the ISO. */
static void cd(char *buf)
{
    static const DWORD chunk[2][4] = { { 2048, 65536, 6144, 131072 }, { 129024, 4096, 67584, 2048 } };
    HANDLE h = CreateFileA("\\\\.\\CdRom0", GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL,
                           OPEN_EXISTING, FILE_FLAG_NO_BUFFERING, NULL);
    ULONG r, t, i;
    if (h == INVALID_HANDLE_VALUE) {
        say("[IDESUM] FAIL no CD: error %lu\n", GetLastError());
        failures++;
        return;
    }
    for (r = 0; r < 8; r++) {
        ULONGLONG at = (16ull << 20) + r * (48ull << 20);
        ULONG c[2] = { 0, 0 };
        for (t = 0; t < 2; t++) {
            ULONG done = 0;
            for (i = r; done < BIG; i++) {
                DWORD n = chunk[t][i % 4];
                char *p = buf + starts[(i + t) % COUNT(starts)];
                if (n > BIG - done)
                    n = BIG - done;
                if (!io(h, FALSE, at + done, p, n))
                    break;
                c[t] = crc(c[t], (unsigned char *)p, n);
                done += n;
            }
        }
        say("[IDESUM] cd %I64x len %x crc %08lx\n", at, BIG, c[0]);
        if (c[0] != c[1]) {
            say("[IDESUM] FAIL cd %I64x: second read has crc %08lx\n", at, c[1]);
            failures++;
        }
    }
    CloseHandle(h);
}

int main(void)
{
    char *buf = VirtualAlloc(NULL, BIG + 65536, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
    char name[32];
    HANDLE h = INVALID_HANDLE_VALUE;
    ULONG d, g, n = 0, t0;
    DWORD got;

    for (d = 0; d < 8; d++) {
        sprintf(name, "\\\\.\\PhysicalDrive%lu", d);
        h = CreateFileA(name, GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL,
                        OPEN_EXISTING, FILE_FLAG_NO_BUFFERING, NULL);
        if (h == INVALID_HANDLE_VALUE)
            continue;
        if (ReadFile(h, buf, 512, &got, NULL) && got == 512 && !memcmp(buf, "IDESUM01", 8))
            break;
        CloseHandle(h);
        h = INVALID_HANDLE_VALUE;
    }
    if (h == INVALID_HANDLE_VALUE) {
        say("[IDESUM] FAIL no disk from mkdisk.py\n");
        failures++;
    } else {
        n = *(ULONG *)(buf + 8);
        say("[IDESUM] %s has %lu regions\n", name, n);
        for (g = 0; g < n; g++) {
            t0 = GetTickCount();
            if (pass(h, buf, g, FALSE, n) && pass(h, buf, g, FALSE, n + 3))
                say("[IDESUM] region %lu ok, read twice in %lu ms\n", g, GetTickCount() - t0);
        }
        t0 = GetTickCount();
        if (pass(h, buf, n, TRUE, n)) {
            say("[IDESUM] region %lu written in %lu ms\n", n, GetTickCount() - t0);
            if (pass(h, buf, n, FALSE, n + 5) && io(h, FALSE, 0, buf, 512)) {
                *(ULONG *)(buf + 8) = n + 1;
                if (io(h, TRUE, 0, buf, 512))
                    say("[IDESUM] region %lu ok, read back\n", n);
            }
        }
        if (!FlushFileBuffers(h))
            say("[IDESUM] flush: error %lu\n", GetLastError());
        CloseHandle(h);
    }
    cd(buf);
    say("[IDESUM] done VERDICT=%s\n", failures ? "FAIL" : "PASS");
    return failures != 0;
}
