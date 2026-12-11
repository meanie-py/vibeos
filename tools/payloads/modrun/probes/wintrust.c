/* modrun probe: wintrust (dll/win32/wintrust -> wintrust-rust), shipping Rust against the
 * pre-flip C.
 *
 * Staged twice: as wintrust_c.exe it loads wintrust_c.dll (the C oracle) from its directory,
 * as wintrust_probe.exe the system wintrust.dll. Every call goes through GetProcAddress on
 * that one module, and only values are printed, so the two runs diff byte for byte.
 *
 * Aimed at what three translation bugs broke and Wine's suite grades thinly:
 *  - WVT_ISINSTRUCT expanded as sizeof(struct) + sizeof(member) <= cbStruct: WinVerifyTrust
 *    then ignored dwStateAction (no state handle from VERIFY, nothing for CLOSE to free).
 *  - `case ASN_CONSTRUCTOR | ASN_CONTEXT | 1:` as a three-way Rust OR pattern: SPC_LINK
 *    moniker (0xa1) and file (0xa2) never reached their decode arms.
 *  - SPC_PE_IMAGE_DATA / SPC_INDIRECT_DATA round trips, catalog-admin hashing, IsCatalogFile.
 * Note: WinVerifyTrust's policy callbacks come from the REGISTERED provider (the system
 * wintrust.dll) in both variants; what differs is wintrust_main's dispatch and state logic. */
#include <windows.h>
#include <wincrypt.h>
#include <wintrust.h>
#include <mscat.h>
#include <softpub.h>
#include <stdio.h>

typedef BOOL(WINAPI *ENCODE)(DWORD, LPCSTR, const void *, BYTE *, DWORD *);
typedef BOOL(WINAPI *DECODE)(DWORD, LPCSTR, const BYTE *, DWORD, DWORD, void *, DWORD *);
typedef LONG(WINAPI *WVT)(HWND, GUID *, LPVOID);
typedef BOOL(WINAPI *ACQ)(HCATADMIN *, const GUID *, DWORD);
typedef BOOL(WINAPI *REL)(HCATADMIN, DWORD);
typedef BOOL(WINAPI *CALC)(HANDLE, DWORD *, BYTE *, DWORD);
typedef BOOL(WINAPI *ISCAT)(HANDLE, WCHAR *);
typedef void(WINAPI *GETFLAGS)(DWORD *);

static HMODULE dll;
/* The system directory, not a literal: the live CD runs from X:\reactos, an install from C:. */
static WCHAR sysdir[MAX_PATH];

static const WCHAR *sys(const WCHAR *name)
{
    static WCHAR buf[4][MAX_PATH];
    static int n;
    WCHAR *b = buf[n++ & 3];
    lstrcpyW(b, sysdir);
    lstrcatW(b, L"\\");
    lstrcatW(b, name);
    return b;
}

static void hex(const char *tag, const BYTE *p, DWORD n)
{
    DWORD i;
    printf("%s %lu:", tag, (unsigned long)n);
    for (i = 0; i < n; i++)
        printf("%02x", p[i]);
    printf("\n");
}

/* Encode `link`, print the bytes, decode them back and print what came out. */
static void spc_link(const char *name, SPC_LINK *link)
{
    ENCODE enc = (ENCODE)GetProcAddress(dll, "WVTAsn1SpcLinkEncode");
    DECODE dec = (DECODE)GetProcAddress(dll, "WVTAsn1SpcLinkDecode");
    BYTE buf[256], out[512];
    DWORD n = sizeof(buf), m = sizeof(out);
    BOOL ok;
    if (!enc || !dec)
    {
        printf("link %s: missing export\n", name);
        return;
    }
    ok = enc(X509_ASN_ENCODING, SPC_LINK_STRUCT, link, buf, &n);
    printf("link %s encode %d %lu\n", name, ok, ok ? 0 : (unsigned long)GetLastError());
    if (!ok)
        return;
    hex("  der", buf, n);
    ok = dec(X509_ASN_ENCODING, SPC_LINK_STRUCT, buf, n, 0, out, &m);
    printf("  decode %d %lu size %lu\n", ok, ok ? 0 : (unsigned long)GetLastError(),
           (unsigned long)m);
    if (!ok)
        return;
    {
        SPC_LINK *l = (SPC_LINK *)out;
        printf("  choice %lu\n", (unsigned long)l->dwLinkChoice);
        if (l->dwLinkChoice == SPC_URL_LINK_CHOICE || l->dwLinkChoice == SPC_FILE_LINK_CHOICE)
            printf("  str '%ls'\n", l->pwszUrl ? l->pwszUrl : L"(null)");
        else if (l->dwLinkChoice == SPC_MONIKER_LINK_CHOICE)
        {
            hex("  classid", l->Moniker.ClassId, sizeof(l->Moniker.ClassId));
            hex("  data", l->Moniker.SerializedData.pbData, l->Moniker.SerializedData.cbData);
        }
    }
    /* A truncated encoding must fail the same way in both. */
    m = sizeof(out);
    ok = dec(X509_ASN_ENCODING, SPC_LINK_STRUCT, buf, n - 1, 0, out, &m);
    printf("  truncated %d %08lx\n", ok, ok ? 0 : (unsigned long)GetLastError());
}

static void links(void)
{
    static WCHAR url[] = L"http://winehq.org/";
    static WCHAR file[] = L"C:\\reactos\\system32\\ntdll.dll";
    static BYTE data[] = {1, 2, 3, 4, 5, 0xa1, 0xa2};
    static BYTE bad[] = {0xa3, 0x00};
    SPC_LINK l;
    memset(&l, 0, sizeof(l));
    l.dwLinkChoice = SPC_URL_LINK_CHOICE;
    l.pwszUrl = url;
    spc_link("url", &l);
    l.dwLinkChoice = SPC_FILE_LINK_CHOICE;
    l.pwszFile = file;
    spc_link("file", &l);
    memset(&l, 0, sizeof(l));
    l.dwLinkChoice = SPC_MONIKER_LINK_CHOICE;
    memset(l.Moniker.ClassId, 0xc3, sizeof(l.Moniker.ClassId));
    l.Moniker.SerializedData.cbData = sizeof(data);
    l.Moniker.SerializedData.pbData = data;
    spc_link("moniker", &l);
    l.dwLinkChoice = 42;
    spc_link("bad-choice", &l);
    {
        DECODE dec = (DECODE)GetProcAddress(dll, "WVTAsn1SpcLinkDecode");
        BYTE out[256];
        DWORD m = sizeof(out);
        BOOL ok = dec(X509_ASN_ENCODING, SPC_LINK_STRUCT, bad, sizeof(bad), 0, out, &m);
        printf("link unknown-tag decode %d %08lx\n", ok, ok ? 0 : (unsigned long)GetLastError());
    }
}

static void pe_image(void)
{
    ENCODE enc = (ENCODE)GetProcAddress(dll, "WVTAsn1SpcPeImageDataEncode");
    DECODE dec = (DECODE)GetProcAddress(dll, "WVTAsn1SpcPeImageDataDecode");
    static BYTE flags[] = {0x80};
    static WCHAR file[] = L"x.exe";
    SPC_LINK link;
    SPC_PE_IMAGE_DATA img;
    BYTE buf[256], out[512];
    DWORD n = sizeof(buf), m = sizeof(out);
    BOOL ok;
    memset(&img, 0, sizeof(img));
    memset(&link, 0, sizeof(link));
    link.dwLinkChoice = SPC_FILE_LINK_CHOICE;
    link.pwszFile = file;
    img.Flags.cbData = sizeof(flags);
    img.Flags.pbData = flags;
    img.Flags.cUnusedBits = 1;
    img.pFile = &link;
    ok = enc(X509_ASN_ENCODING, SPC_PE_IMAGE_DATA_STRUCT, &img, buf, &n);
    printf("peimage encode %d %lu\n", ok, ok ? 0 : (unsigned long)GetLastError());
    if (!ok)
        return;
    hex("  der", buf, n);
    ok = dec(X509_ASN_ENCODING, SPC_PE_IMAGE_DATA_STRUCT, buf, n, 0, out, &m);
    printf("  decode %d size %lu\n", ok, (unsigned long)m);
    if (ok)
    {
        SPC_PE_IMAGE_DATA *d = (SPC_PE_IMAGE_DATA *)out;
        hex("  flags", d->Flags.pbData, d->Flags.cbData);
        printf("  unused %lu file %s\n", (unsigned long)d->Flags.cUnusedBits,
               d->pFile ? "set" : "null");
        if (d->pFile)
            printf("  file choice %lu '%ls'\n", (unsigned long)d->pFile->dwLinkChoice,
                   d->pFile->pwszFile);
    }
}

static void catadmin(void)
{
    ACQ acq = (ACQ)GetProcAddress(dll, "CryptCATAdminAcquireContext");
    REL rel = (REL)GetProcAddress(dll, "CryptCATAdminReleaseContext");
    CALC calc = (CALC)GetProcAddress(dll, "CryptCATAdminCalcHashFromFileHandle");
    ISCAT iscat = (ISCAT)GetProcAddress(dll, "IsCatalogFile");
    HCATADMIN h = NULL;
    BOOL ok;
    HANDLE f;
    BYTE hash[64];
    DWORD n;
    ok = acq(&h, NULL, 0);
    printf("catadmin acquire %d %s\n", ok, h ? "handle" : "null");
    ok = acq(NULL, NULL, 0);
    printf("catadmin acquire-null %d %lu\n", ok, ok ? 0 : (unsigned long)GetLastError());
    f = CreateFileW(sys(L"ntdll.dll"), GENERIC_READ, FILE_SHARE_READ, NULL,
                    OPEN_EXISTING, 0, NULL);
    printf("open ntdll %s\n", f == INVALID_HANDLE_VALUE ? "fail" : "ok");
    if (f != INVALID_HANDLE_VALUE)
    {
        n = 0;
        ok = calc(f, &n, NULL, 0);
        printf("calc size-query %d n=%lu\n", ok, (unsigned long)n);
        n = sizeof(hash);
        SetFilePointer(f, 0, NULL, FILE_BEGIN);
        ok = calc(f, &n, hash, 0);
        printf("calc %d\n", ok);
        if (ok)
            hex("  sha1", hash, n);
        n = 1;
        ok = calc(f, &n, hash, 0);
        printf("calc short %d %lu n=%lu\n", ok, ok ? 0 : (unsigned long)GetLastError(),
               (unsigned long)n);
        SetFilePointer(f, 0, NULL, FILE_BEGIN);
        printf("iscatalog ntdll %d\n", iscat(f, NULL));
        CloseHandle(f);
    }
    ok = calc(INVALID_HANDLE_VALUE, &n, hash, 0);
    printf("calc bad-handle %d %lu\n", ok, ok ? 0 : (unsigned long)GetLastError());
    if (h)
        printf("catadmin release %d\n", rel(h, 0));
}

/* The WVT_ISINSTRUCT bug's site: dwStateAction must be honoured for a full-size struct. */
static void verify(const WCHAR *path, DWORD cbStruct)
{
    WVT wvt = (WVT)GetProcAddress(dll, "WinVerifyTrust");
    GUID action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    WINTRUST_FILE_INFO file;
    WINTRUST_DATA data;
    LONG r;
    memset(&file, 0, sizeof(file));
    file.cbStruct = sizeof(file);
    file.pcwszFilePath = path;
    memset(&data, 0, sizeof(data));
    data.cbStruct = cbStruct;
    data.dwUIChoice = WTD_UI_NONE;
    data.fdwRevocationChecks = WTD_REVOKE_NONE;
    data.dwUnionChoice = WTD_CHOICE_FILE;
    data.pFile = &file;
    data.dwStateAction = WTD_STATEACTION_VERIFY;
    r = wvt(INVALID_HANDLE_VALUE, &action, &data);
    printf("wvt cb=%lu '%ls' verify %08lx state %s\n", (unsigned long)cbStruct,
           wcsrchr(path, L'\\') ? wcsrchr(path, L'\\') + 1 : path,
           (unsigned long)r, data.hWVTStateData ? "set" : "null");
    if (data.hWVTStateData)
    {
        data.dwStateAction = WTD_STATEACTION_CLOSE;
        r = wvt(INVALID_HANDLE_VALUE, &action, &data);
        printf("  close %08lx\n", (unsigned long)r);
    }
}

int main(void)
{
    WCHAR self[MAX_PATH];
    DWORD len = GetModuleFileNameW(NULL, self, MAX_PATH);
    if (len > 6 && !lstrcmpiW(self + len - 6, L"_c.exe"))
    {
        lstrcpyW(self + len - 4, L".dll");
        dll = LoadLibraryW(self);
    }
    else
        dll = LoadLibraryW(L"wintrust.dll");
    if (!dll)
    {
        printf("LoadLibrary failed %lu\n", GetLastError());
        return 1;
    }
    GetSystemDirectoryW(sysdir, MAX_PATH);
    links();
    pe_image();
    catadmin();
    verify(sys(L"notepad.exe"), sizeof(WINTRUST_DATA));
    verify(sys(L"no-such-file.exe"), sizeof(WINTRUST_DATA));
    /* A pre-dwStateAction caller: the state action must be ignored, so no handle. */
    verify(sys(L"notepad.exe"), FIELD_OFFSET(WINTRUST_DATA, dwStateAction));
    {
        GETFLAGS get = (GETFLAGS)GetProcAddress(dll, "WintrustGetRegPolicyFlags");
        DWORD fl = 0xdeadbeef;
        if (get)
            get(&fl);
        printf("policy flags %08lx\n", (unsigned long)fl);
    }
    printf("probe done\n");
    return 0;
}
