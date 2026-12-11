/* advapi32_vista's six exports, C oracle vs Rust (suites/advapi32_vista.yaml).
 *
 * Staged twice: as regvista_c.exe it loads advapi32_vista_c.dll (the pre-flip C, from
 * c_oracle.cmake) from its directory, as regvista.exe the system advapi32_vista.dll. Each run
 * works under its own HKCU\Software\modrun-regvista-<exe> key and prints return codes and
 * the data it reads back, never a key name or a handle, so the two outputs must match byte
 * for byte.
 *
 * Covered: RegSetKeyValueW into nested subkeys, a missing one, and the key itself, RegCopyTreeW from
 * an open key and from a predefined key + subkey (the predefined-key cache), RegDeleteTreeW
 * with and without a subkey (the second empties the key and keeps it), RegDeleteTreeA, and
 * RegLoadMUIString{W,A}: plain, REG_EXPAND_SZ, '@dll,-id' resource strings, a malformed '@'
 * value, a short buffer, a wrong value type, a missing value, bad parameters.
 */
#include <windows.h>
#include <stdio.h>

typedef LONG (WINAPI *PCOPYTREE)(HKEY, LPCWSTR, HKEY);
typedef LONG (WINAPI *PDELTREEW)(HKEY, LPCWSTR);
typedef LONG (WINAPI *PDELTREEA)(HKEY, LPCSTR);
typedef LONG (WINAPI *PSETKEYVALUE)(HKEY, LPCWSTR, LPCWSTR, DWORD, LPCVOID, DWORD);
typedef LONG (WINAPI *PLOADMUIW)(HKEY, LPCWSTR, LPWSTR, DWORD, LPDWORD, DWORD, LPCWSTR);
typedef LONG (WINAPI *PLOADMUIA)(HKEY, LPCSTR, LPSTR, DWORD, LPDWORD, DWORD, LPCSTR);

static PCOPYTREE pRegCopyTreeW;
static PDELTREEW pRegDeleteTreeW;
static PDELTREEA pRegDeleteTreeA;
static PSETKEYVALUE pRegSetKeyValueW;
static PLOADMUIW pRegLoadMUIStringW;
static PLOADMUIA pRegLoadMUIStringA;

static WCHAR root[MAX_PATH];  /* Software\modrun-regvista-<exe> */
static char rootA[MAX_PATH];

static void path(WCHAR *out, const WCHAR *leaf)
{
    lstrcpyW(out, root);
    if (leaf && *leaf) { lstrcatW(out, L"\\"); lstrcatW(out, leaf); }
}

/* Every key and value under k, depth first, in the registry's own order. */
static void dump(HKEY k, int depth)
{
    WCHAR name[256];
    BYTE data[512];
    DWORD i, n, cb, type;
    for (i = 0;; i++) {
        n = 256; cb = sizeof data;
        if (RegEnumValueW(k, i, name, &n, NULL, &type, data, &cb)) break;
        printf("%*sval '%ls' type %lu", depth * 2, "", name, type);
        if (type == REG_SZ || type == REG_EXPAND_SZ) printf(" '%ls'", (WCHAR *)data);
        else if (type == REG_DWORD) printf(" %lu", *(DWORD *)data);
        else printf(" cb %lu", cb);
        printf("\n");
    }
    for (i = 0;; i++) {
        HKEY sub;
        n = 256;
        if (RegEnumKeyExW(k, i, name, &n, NULL, NULL, NULL, NULL)) break;
        printf("%*skey '%ls'\n", depth * 2, "", name);
        if (!RegOpenKeyExW(k, name, 0, KEY_READ, &sub)) { dump(sub, depth + 1); RegCloseKey(sub); }
    }
}

static void dumpat(const char *tag, const WCHAR *leaf)
{
    WCHAR p[MAX_PATH];
    HKEY k;
    LONG rc;
    path(p, leaf);
    rc = RegOpenKeyExW(HKEY_CURRENT_USER, p, 0, KEY_READ, &k);
    printf("%s: open %ld\n", tag, rc);
    if (!rc) { dump(k, 1); RegCloseKey(k); }
}

static void setval(const WCHAR *leaf, const WCHAR *name, DWORD type, const WCHAR *s)
{
    WCHAR p[MAX_PATH];
    HKEY k;
    path(p, leaf);
    RegCreateKeyExW(HKEY_CURRENT_USER, p, 0, NULL, 0, KEY_ALL_ACCESS, NULL, &k, NULL);
    RegSetValueExW(k, name, 0, type, (const BYTE *)s, (lstrlenW(s) + 1) * sizeof(WCHAR));
    RegCloseKey(k);
}

static void muiw(const char *tag, HKEY k, const WCHAR *value, DWORD cb, const WCHAR *dir)
{
    WCHAR buf[256];
    DWORD got = 0xdead;
    LONG rc;
    memset(buf, 0xcc, sizeof buf);
    rc = pRegLoadMUIStringW(k, value, buf, cb, &got, 0, dir);
    printf("muiW %s: %ld", tag, rc);
    if (!rc) printf(" '%ls'", buf);
    printf("\n");
}

static void muia(const char *tag, HKEY k, const char *value, DWORD cb)
{
    char buf[256];
    DWORD got = 0xdead;
    LONG rc;
    memset(buf, 0xcc, sizeof buf);
    rc = pRegLoadMUIStringA(k, value, buf, cb, &got, 0, "");
    printf("muiA %s: %ld", tag, rc);
    if (!rc) printf(" '%s' cb %lu", buf, got);
    printf("\n");
}

int main(void)
{
    WCHAR self[MAX_PATH], *base, p[MAX_PATH], q[MAX_PATH];
    HMODULE dll;
    HKEY src, dst, k;
    DWORD len = GetModuleFileNameW(NULL, self, MAX_PATH), dw;
    LONG rc;

    if (len > 6 && !lstrcmpiW(self + len - 6, L"_c.exe")) {
        /* regvista_c.exe -> advapi32_vista_c.dll beside it */
        WCHAR *slash = self + len;
        while (slash > self && slash[-1] != L'\\') slash--;
        lstrcpyW(slash, L"advapi32_vista_c.dll");
        dll = LoadLibraryW(self);
        len = GetModuleFileNameW(NULL, self, MAX_PATH);
    } else
        dll = LoadLibraryW(L"advapi32_vista.dll");
    if (!dll) { printf("LoadLibrary failed %lu\n", GetLastError()); return 1; }
#define LOAD(n) if (!(p##n = (void *)GetProcAddress(dll, #n))) { printf("no %s\n", #n); return 1; }
    LOAD(RegCopyTreeW) LOAD(RegDeleteTreeW) LOAD(RegDeleteTreeA) LOAD(RegSetKeyValueW)
    LOAD(RegLoadMUIStringW) LOAD(RegLoadMUIStringA)

    base = self + len;
    while (base > self && base[-1] != L'\\') base--;
    wsprintfW(root, L"Software\\modrun-regvista-%s", base);
    wsprintfA(rootA, "Software\\modrun-regvista-%ls", base);
    pRegDeleteTreeW(HKEY_CURRENT_USER, root); /* a previous run's leftovers */

    /* RegSetKeyValueW OPENS its subkey (NtOpenKey, unlike Windows and Wine, which create it):
     * the tree is made first, and one missing subkey is tried on its own. NULL writes on the
     * key itself. */
    path(p, L"src");
    rc = RegCreateKeyExW(HKEY_CURRENT_USER, p, 0, NULL, 0, KEY_ALL_ACCESS, NULL, &src, NULL);
    printf("create src: %ld\n", rc);
    {
        static const WCHAR *const tree[] = { L"a\\b", L"c\\d\\e" };
        int t;
        for (t = 0; t < 2; t++) {
            HKEY sub;
            rc = RegCreateKeyExW(src, tree[t], 0, NULL, 0, KEY_ALL_ACCESS, NULL, &sub, NULL);
            printf("create %ls: %ld\n", tree[t], rc);
            if (!rc) RegCloseKey(sub);
        }
    }
    rc = pRegSetKeyValueW(src, L"nosuch\\x", L"s", REG_SZ, L"x", 4);
    printf("setkeyvalue missing subkey: %ld\n", rc);
    rc = pRegSetKeyValueW(src, L"a\\b", L"s", REG_SZ, L"hello", 12);
    printf("setkeyvalue nested sz: %ld\n", rc);
    dw = 42;
    rc = pRegSetKeyValueW(src, L"a", L"d", REG_DWORD, &dw, sizeof dw);
    printf("setkeyvalue dword: %ld\n", rc);
    rc = pRegSetKeyValueW(src, NULL, L"top", REG_SZ, L"root", 10);
    printf("setkeyvalue null subkey: %ld\n", rc);
    rc = pRegSetKeyValueW(src, L"", L"", REG_SZ, L"default", 16);
    printf("setkeyvalue default value: %ld\n", rc);
    rc = pRegSetKeyValueW(src, L"c\\d\\e", NULL, REG_BINARY, "\1\2\3", 3);
    printf("setkeyvalue deep binary: %ld\n", rc);
    rc = pRegSetKeyValueW(HKEY_CURRENT_USER, p, L"viapredef", REG_SZ, L"p", 4);
    printf("setkeyvalue predefined: %ld\n", rc);
    dumpat("src", L"src");

    /* RegCopyTreeW: from the open key, then from HKCU + subkey. */
    path(q, L"dst1");
    RegCreateKeyExW(HKEY_CURRENT_USER, q, 0, NULL, 0, KEY_ALL_ACCESS, NULL, &dst, NULL);
    rc = pRegCopyTreeW(src, NULL, dst);
    printf("copytree key: %ld\n", rc);
    RegCloseKey(dst);
    dumpat("dst1", L"dst1");
    path(q, L"dst2");
    RegCreateKeyExW(HKEY_CURRENT_USER, q, 0, NULL, 0, KEY_ALL_ACCESS, NULL, &dst, NULL);
    path(p, L"src\\a");
    rc = pRegCopyTreeW(HKEY_CURRENT_USER, p, dst);
    printf("copytree predefined+subkey: %ld\n", rc);
    rc = pRegCopyTreeW(src, L"missing", dst);
    printf("copytree missing: %ld\n", rc);
    RegCloseKey(dst);
    dumpat("dst2", L"dst2");

    /* RegDeleteTreeW: NULL subkey empties the key and keeps it; a subkey goes whole. */
    path(q, L"dst1");
    RegOpenKeyExW(HKEY_CURRENT_USER, q, 0, KEY_ALL_ACCESS, &dst);
    rc = pRegDeleteTreeW(dst, NULL);
    printf("deletetree null: %ld\n", rc);
    RegCloseKey(dst);
    dumpat("dst1 emptied", L"dst1");
    path(q, L"dst2");
    rc = pRegDeleteTreeW(HKEY_CURRENT_USER, q);
    printf("deletetree subkey: %ld\n", rc);
    dumpat("dst2 deleted", L"dst2");
    rc = pRegDeleteTreeW(HKEY_CURRENT_USER, q);
    printf("deletetree again: %ld\n", rc);

    /* RegLoadMUIString{W,A} */
    path(p, L"mui");
    RegCreateKeyExW(HKEY_CURRENT_USER, p, 0, NULL, 0, KEY_ALL_ACCESS, NULL, &k, NULL);
    setval(L"mui", L"plain", REG_SZ, L"just text");
    setval(L"mui", L"expand", REG_EXPAND_SZ, L"%SystemRoot% here");
    setval(L"mui", L"res", REG_SZ, L"@shell32.dll,-209");
    setval(L"mui", L"resexp", REG_EXPAND_SZ, L"@%SystemRoot%\\system32\\shell32.dll,-210");
    setval(L"mui", L"nocomma", REG_SZ, L"@shell32.dll");
    setval(L"mui", L"noid", REG_SZ, L"@shell32.dll,-999999");
    dw = 7;
    RegSetValueExW(k, L"dword", 0, REG_DWORD, (BYTE *)&dw, sizeof dw);
    muiw("plain", k, L"plain", 512, NULL);
    muiw("expand", k, L"expand", 512, NULL);
    muiw("res", k, L"res", 512, NULL);
    muiw("res expanded path", k, L"resexp", 512, NULL);
    muiw("res short buffer", k, L"res", 8, NULL);
    muiw("plain short buffer", k, L"plain", 8, NULL);
    muiw("malformed @", k, L"nocomma", 512, NULL);
    muiw("missing id", k, L"noid", 512, NULL);
    muiw("dword", k, L"dword", 512, NULL);
    muiw("missing value", k, L"absent", 512, NULL);
    muiw("basedir", k, L"plain", 512, L"C:\\");
    muiw("empty basedir", k, L"plain", 512, L"");
    rc = pRegLoadMUIStringW(NULL, L"plain", p, 512, NULL, 0, NULL);
    printf("muiW null key: %ld\n", rc);
    rc = pRegLoadMUIStringW(k, L"plain", NULL, 512, NULL, 0, NULL);
    printf("muiW null buffer: %ld\n", rc);
    muia("plain", k, "plain", 256);
    muia("res", k, "res", 256);
    muia("short", k, "plain", 5);
    muia("missing", k, "absent", 256);
    RegCloseKey(k);

    /* RegDeleteTreeA on the whole run root */
    RegCloseKey(src);
    rc = pRegDeleteTreeA(HKEY_CURRENT_USER, rootA);
    printf("deletetreeA root: %ld\n", rc);
    rc = RegOpenKeyExW(HKEY_CURRENT_USER, root, 0, KEY_READ, &k);
    printf("root after: %ld\n", rc);
    printf("probe done\n");
    return 0;
}
