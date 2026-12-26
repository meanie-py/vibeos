/* modrun probe: structures whose fields have to lie where programs built against Windows' own
 * headers put them. The offsets are written out here, as measured on Windows 11, so that this
 * test doesn't depend on any header. */
#include <windows.h>
#include <ddeml.h>
#include <lmcons.h>
#include <lmapibuf.h>
#include <stdio.h>
#include <string.h>

#define WIDE (sizeof(void *) == 8)
/* VALENTW: name, length, pointer, type */
#define VAL_SIZE (WIDE ? 32 : 16)
#define VAL_PTR (WIDE ? 16 : 8)
#define VAL_TYPE (WIDE ? 24 : 12)
#define AT(p, off, type) (*(type *)((BYTE *)(p) + (off)))

static void values(BOOL unicode)
{
    static const WCHAR *const names[3] = { L"three", L"one", L"two" };
    static const char *const names_a[3] = { "three", "one", "two" };
    static const BYTE bin[5] = { 1, 2, 3, 4, 5 };
    BYTE list[3 * 32 + 8], buf[64];
    DWORD d = 0x11223344, total = sizeof(buf);
    LONG r;
    HKEY key;
    int i;

    RegCreateKeyExW(HKEY_CURRENT_USER, L"Software\\apilayout", 0, NULL, 0, KEY_ALL_ACCESS, NULL, &key, NULL);
    RegSetValueExW(key, L"one", 0, REG_DWORD, (BYTE *)&d, 4);
    RegSetValueExW(key, L"two", 0, REG_SZ, (BYTE *)L"abc", 8);
    RegSetValueExW(key, L"three", 0, REG_BINARY, bin, 5);
    memset(list, 0xcc, sizeof(list));
    for (i = 0; i < 3; i++)
        AT(list, i * VAL_SIZE, const void *) = unicode ? (const void *)names[i] : names_a[i];
    r = unicode ? RegQueryMultipleValuesW(key, (PVALENTW)list, 3, (WCHAR *)buf, &total)
                : RegQueryMultipleValuesA(key, (PVALENTA)list, 3, (char *)buf, &total);
    printf("values %c: r=%ld total=%lu", unicode ? 'W' : 'A', r, total);
    for (i = 0; i < 3; i++) {
        BYTE *entry = list + i * VAL_SIZE;
        printf(" [%lu at %ld type %lu]", AT(entry, sizeof(void *), DWORD),
               (long)(AT(entry, VAL_PTR, ULONG_PTR) - (ULONG_PTR)buf), AT(entry, VAL_TYPE, DWORD));
    }
    printf(" beyond=%s\n", AT(list, 3 * VAL_SIZE, DWORD) == 0xcccccccc ? "untouched" : "written");
    RegCloseKey(key);
    RegDeleteKeyW(HKEY_CURRENT_USER, L"Software\\apilayout");
}

static HDDEDATA CALLBACK dde_event(UINT type, UINT fmt, HCONV conv, HSZ a, HSZ b, HDDEDATA data,
                                   ULONG_PTR x, ULONG_PTR y)
{
    return type == XTYP_CONNECT ? (HDDEDATA)(ULONG_PTR)TRUE : NULL;
}

static void dde(void)
{
    ULONG_PTR user = WIDE ? (ULONG_PTR)0x1122334455667788ull : 0x55667788;
    BYTE info[256];
    DWORD instance = 0;
    HSZ service, topic;
    HCONV conv;
    BOOL set;
    UINT r;

    DdeInitializeW(&instance, dde_event, APPCLASS_STANDARD, 0);
    service = DdeCreateStringHandleW(instance, L"LayoutService", CP_WINUNICODE);
    topic = DdeCreateStringHandleW(instance, L"LayoutTopic", CP_WINUNICODE);
    DdeNameService(instance, service, NULL, DNS_REGISTER);
    conv = DdeConnect(instance, service, topic, NULL);
    set = DdeSetUserHandle(conv, QID_SYNC, user);
    memset(info, 0xcc, sizeof(info));
    AT(info, 0, DWORD) = WIDE ? 144 : 96;
    r = DdeQueryConvInfo(conv, QID_SYNC, (PCONVINFO)info);
    printf("dde: connected=%d set=%d queried=%d user=%d topic=%d windows=%d\n", conv != NULL, set, r != 0,
           AT(info, WIDE ? 8 : 4, ULONG_PTR) == user,
           DdeCmpStringHandles(AT(info, WIDE ? 40 : 20, HSZ), topic) == 0,
           IsWindow(AT(info, WIDE ? 128 : 88, HWND)) && IsWindow(AT(info, WIDE ? 136 : 92, HWND)));
    DdeUninitialize(instance);
}

static int CALLBACK record(HDC dc, HANDLETABLE *table, const ENHMETARECORD *rec, int count, LPARAM arg)
{
    BYTE pen[128];
    BOOL ok = PlayEnhMetaFileRecord(dc, table, rec, count);
    if (rec->iType == EMR_EXTCREATEPEN) {
        /* GetObject answers with the pen as this process has it: the hatch is pointer-sized */
        int i, size = GetObjectW(table->objectHandle[1], sizeof(pen), pen);
        DWORD styles = AT(pen, WIDE ? 24 : 20, DWORD);
        printf("pen: played=%d object=%d style=%lx width=%lu brush=%lu color=%lx hatch=%lu entries=%lu:",
               ok, size > 0, AT(pen, 0, DWORD), AT(pen, 4, DWORD), AT(pen, 8, DWORD), AT(pen, 12, DWORD),
               (DWORD)AT(pen, 16, ULONG_PTR), styles);
        for (i = 0; i < (int)styles && i < 4; i++)
            printf(" %lu", AT(pen, (WIDE ? 28 : 24) + 4 * i, DWORD));
        printf("\n");
    }
    return ok;
}

static void metafile(DWORD style, DWORD width, DWORD brush, DWORD hatch, DWORD entries)
{
    static const DWORD lengths[4] = { 7, 3, 2, 5 };
    DWORD file[64] = { 0 }, *p = file + sizeof(ENHMETAHEADER) / 4;
    DWORD pen_size = 56 + 4 * entries;
    ENHMETAHEADER *head = (ENHMETAHEADER *)file;
    RECT whole = { 0, 0, 64, 64 };
    HENHMETAFILE emf;
    HDC dc = CreateCompatibleDC(NULL);
    BITMAPINFO bmi = { { sizeof(BITMAPINFOHEADER), 64, -64, 1, 32, BI_RGB } };
    DWORD *bits;
    HBITMAP bitmap = CreateDIBSection(dc, &bmi, DIB_RGB_COLORS, (void **)&bits, NULL, 0);
    HGDIOBJ old = SelectObject(dc, bitmap);
    int i, drawn = 0;

    /* the record as Windows writes it: seven DWORDs, then the pen with a 32-bit hatch */
    p[0] = EMR_EXTCREATEPEN; p[1] = pen_size; p[2] = 1; p[3] = pen_size; p[5] = pen_size;
    p[7] = style; p[8] = width; p[9] = brush; p[10] = RGB(10, 20, 30); p[11] = hatch; p[12] = entries;
    memcpy(p + 13, lengths, 4 * entries);
    p += pen_size / 4;
    p[0] = EMR_SELECTOBJECT; p[1] = 12; p[2] = 1; p += 3;
    p[0] = EMR_MOVETOEX; p[1] = 16; p[2] = 4; p[3] = 32; p += 4;
    p[0] = EMR_LINETO; p[1] = 16; p[2] = 60; p[3] = 32; p += 4;
    p[0] = EMR_EOF; p[1] = 20; p[4] = 20; p += 5;
    head->iType = EMR_HEADER;
    head->nSize = sizeof(ENHMETAHEADER);
    head->rclBounds.right = head->rclBounds.bottom = 63;
    head->rclFrame.right = head->rclFrame.bottom = 1693;
    head->dSignature = ENHMETA_SIGNATURE;
    head->nVersion = 0x10000;
    head->nBytes = (DWORD)((BYTE *)p - (BYTE *)file);
    head->nRecords = 6;
    head->nHandles = 2;
    head->szlDevice.cx = 1024; head->szlDevice.cy = 768;
    head->szlMillimeters.cx = 271; head->szlMillimeters.cy = 203;

    PatBlt(dc, 0, 0, 64, 64, WHITENESS);
    emf = SetEnhMetaFileBits(head->nBytes, (BYTE *)file);
    if (!emf || !EnumEnhMetaFile(dc, emf, record, NULL, &whole))
        printf("metafile: not played, file=%d\n", emf != NULL);
    GdiFlush();
    for (i = 0; i < 64 * 64; i++)
        drawn += (bits[i] & 0xffffff) == 0x0a141e;
    printf("line: %s\n", drawn ? "in the pen's color" : "missing");
    DeleteEnhMetaFile(emf);
    SelectObject(dc, old);
    DeleteObject(bitmap);
    DeleteDC(dc);
}

/* at.exe hands a job to the scheduler; read back what arrived. Windows 11 no longer takes such jobs. */
static void job(void)
{
    typedef DWORD(WINAPI * enum_t)(LPWSTR, BYTE **, DWORD, DWORD *, DWORD *, DWORD *);
    typedef DWORD(WINAPI * del_t)(LPWSTR, DWORD, DWORD);
    HMODULE netapi = LoadLibraryW(L"netapi32.dll");
    enum_t list = (enum_t)GetProcAddress(netapi, "NetScheduleJobEnum");
    del_t del = (del_t)GetProcAddress(netapi, "NetScheduleJobDel");
    WCHAR line[] = L"at.exe 13:37 /every:1,15 cmd.exe";
    STARTUPINFOW si = { sizeof(si) };
    PROCESS_INFORMATION pi;
    BYTE *jobs = NULL;
    DWORD i, r, code = ~0u, read = 0, total = 0, resume = 0, stride = WIDE ? 32 : 20;

    if (CreateProcessW(NULL, line, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi)) {
        WaitForSingleObject(pi.hProcess, 60000);
        GetExitCodeProcess(pi.hProcess, &code);
    }
    r = list(NULL, &jobs, MAX_PREFERRED_LENGTH, &read, &total, &resume);
    printf("job: at=%lu enum=%lu jobs=%lu\n", code, r, read);
    for (i = 0; !r && i < read; i++) {
        BYTE *j = jobs + i * stride;
        int days = WIDE ? 16 : 8;
        printf("job: time=%lu days=%lx weekdays=%x\n", (DWORD)AT(j, WIDE ? 8 : 4, ULONG_PTR),
               AT(j, days, DWORD), AT(j, days + 4, BYTE));
        del(NULL, AT(j, 0, DWORD), AT(j, 0, DWORD));
    }
}

int main(int argc, char **argv)
{
    setvbuf(stdout, NULL, _IONBF, 0);
    if (argc > 1 && !strcmp(argv[1], "job")) {
        job();
    } else {
        values(TRUE);
        values(FALSE);
        dde();
        metafile(PS_GEOMETRIC | PS_SOLID | PS_ENDCAP_FLAT, 6, BS_HATCHED, HS_CROSS, 0);
        metafile(PS_GEOMETRIC | PS_USERSTYLE | PS_ENDCAP_FLAT, 6, BS_SOLID, 0, 4);
    }
    puts("probe done");
    return 0;
}
