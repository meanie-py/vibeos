/* modrun probe: the icon and the version of a 16-bit program, with its header at an even and at
 * an odd place in the file. The program is written here, byte by byte. */
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static BYTE image[8192];

static void w16(DWORD at, WORD v) { memcpy(image + at, &v, 2); }
static void w32(DWORD at, DWORD v) { memcpy(image + at, &v, 4); }

/* One block of a 16-bit version resource; returns its start, `*at` moves behind the header. */
static DWORD block(DWORD *at, DWORD base, const char *key, const void *value, WORD size)
{
    DWORD start = *at;
    w16(start + 2, size);
    strcpy((char *)image + start + 4, key);
    *at = base + ((start - base + 4 + (DWORD)strlen(key) + 1 + 3) & ~3u);
    memcpy(image + *at, value, size);
    *at = base + ((*at - base + size + 3) & ~3u);
    return start;
}

static DWORD version(DWORD base)
{
    VS_FIXEDFILEINFO fixed = { 0xfeef04bd, 0x10000, 0x00030002, 0x00050004 };
    DWORD at = base, root, info, table, value;
    root = block(&at, base, "VS_VERSION_INFO", &fixed, sizeof(fixed));
    info = block(&at, base, "StringFileInfo", "", 0);
    table = block(&at, base, "040904E4", "", 0);
    value = block(&at, base, "ProductName", "Sixteen", 8);
    w16(value, (WORD)(at - value));
    w16(table, (WORD)(at - table));
    w16(info, (WORD)(at - info));
    w16(root, (WORD)(at - root));
    return at - base;
}

/* a resource: its type's entry with the one name entry behind it */
static DWORD entry(DWORD table, WORD type, DWORD where, DWORD size, WORD id)
{
    w16(table, type | 0x8000);
    w16(table + 2, 1);
    w16(table + 8, (WORD)(where >> 4));
    w16(table + 10, (WORD)((size + 15) >> 4));
    w16(table + 12, 0x1c30);
    w16(table + 14, id | 0x8000);
    return table + 20;
}

static void check(DWORD header, const WCHAR *name)
{
    const DWORD group = 0x400, icon = 0x500, vers = 0x900, bits = 40 + 64 + 512 + 128;
    DWORD table = header + 64, at, written, handle = 0, size, i, versize;
    WCHAR path[MAX_PATH];
    HANDLE file;
    HICON found = NULL;
    ICONINFO info = { 0 };
    BITMAP bm = { 0 };
    UINT count, got;
    BYTE *data;
    VS_FIXEDFILEINFO *fixed = NULL;
    char *product = NULL;
    UINT len;

    memset(image, 0, sizeof(image));
    w16(0, 0x5a4d);
    w16(0x02, 0x80); w16(0x04, 1); w16(0x08, 4); w16(0x18, 0x40); /* a DOS program with a second header */
    w32(0x3c, header);
    /* the icon: 32x32, 16 colors, all of it color 1 (red), nothing transparent */
    w32(icon, 40); w32(icon + 4, 32); w32(icon + 8, 64); w16(icon + 12, 1); w16(icon + 14, 4);
    w32(icon + 40 + 4, 0x00ff0000);
    memset(image + icon + 40 + 64, 0x11, 512);
    w16(group + 2, 1); w16(group + 4, 1);
    image[group + 6] = 32; image[group + 7] = 32; image[group + 8] = 16;
    w16(group + 10, 1); w16(group + 12, 4); w32(group + 14, bits); w16(group + 18, 1);
    versize = version(vers);

    w16(table, 4); /* resources lie at multiples of 1 << 4 */
    at = entry(table + 2, 14, group, 20, 1);
    at = entry(at, 3, icon, bits, 1);
    at = entry(at, 16, vers, versize, 1);
    at += 2; /* the type 0 that ends the table */
    w16(header, 0x454e); image[header + 2] = 5; image[header + 3] = 10;
    w16(header + 0x0c, 0x0302);
    w16(header + 0x22, 64); w16(header + 0x24, 64);
    for (i = 0x26; i <= 0x2a; i += 2) w16(header + i, (WORD)(at - header));
    w16(header + 0x32, 4); w16(header + 0x34, 3);
    image[header + 0x36] = 2; w16(header + 0x3e, 0x030a);

    GetTempPathW(MAX_PATH, path);
    wcscat(path, name);
    file = CreateFileW(path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
    if (file == INVALID_HANDLE_VALUE) { /* the live CD has no temporary folder; the test disk is C: */
        wsprintfW(path, L"C:\\%s", name);
        file = CreateFileW(path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
    }
    WriteFile(file, image, sizeof(image), &written, NULL);
    CloseHandle(file);

    count = PrivateExtractIconsW(path, 0, 0, 0, NULL, NULL, 0, 0);
    got = PrivateExtractIconsW(path, 0, 32, 32, &found, NULL, 1, 0);
    if (found && GetIconInfo(found, &info))
        GetObjectW(info.hbmColor, sizeof(bm), &bm);
    printf("%s: icons=%u extracted=%u width=%ld", header & 1 ? "odd" : "even", count, got, bm.bmWidth);
    if (info.hbmColor) {
        HDC dc = CreateCompatibleDC(NULL);
        SelectObject(dc, info.hbmColor);
        printf(" color=%lx", GetPixel(dc, 16, 16));
        DeleteDC(dc);
    }
    size = GetFileVersionInfoSizeW(path, &handle);
    data = calloc(1, size + 16);
    if (size && GetFileVersionInfoW(path, 0, size, data)) {
        VerQueryValueA(data, "\\", (void **)&fixed, &len);
        VerQueryValueA(data, "\\StringFileInfo\\040904E4\\ProductName", (void **)&product, &len);
    }
    printf(" version=%lx.%lx product=%s\n", fixed ? fixed->dwFileVersionMS : 0,
           fixed ? fixed->dwFileVersionLS : 0, product ? product : "none");
    free(data);
    DestroyIcon(found);
    DeleteFileW(path);
}

int main(void)
{
    setvbuf(stdout, NULL, _IONBF, 0);
    check(0x80, L"nefile_even.exe");
    check(0x81, L"nefile_odd.exe");
    puts("probe done");
    return 0;
}
