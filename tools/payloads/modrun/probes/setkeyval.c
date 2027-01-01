/*
 * RegSetKeyValueW and RegSetKeyValueA with a subkey that isn't there yet, one that is, an empty
 * and no name, and one below a key that was opened for reading only.
 */
#include <windows.h>
#include <stdio.h>

#define ROOT L"Software\\modrun-setkeyval"

static void show(const char *what, LONG rc, const wchar_t *key, const wchar_t *name)
{
    wchar_t text[32] = L"";
    DWORD size = sizeof(text);
    LONG got = RegGetValueW(HKEY_CURRENT_USER, key, name, RRF_RT_REG_SZ, NULL, text, &size);
    printf("%s: %ld, read %ld '%ls'\n", what, rc, got, got ? L"" : text);
}
int main(void)
{
    HKEY root, reading;
    LONG rc;
    setvbuf(stdout, NULL, _IONBF, 0);
    RegDeleteTreeW(HKEY_CURRENT_USER, ROOT);
    rc = RegSetKeyValueW(HKEY_CURRENT_USER, ROOT L"\\a\\b", L"v", REG_SZ, L"wide", 10);
    show("new", rc, ROOT L"\\a\\b", L"v");
    rc = RegSetKeyValueW(HKEY_CURRENT_USER, ROOT L"\\a\\b", L"v", REG_SZ, L"again", 12);
    show("there", rc, ROOT L"\\a\\b", L"v");
    rc = RegSetKeyValueA(HKEY_CURRENT_USER, "Software\\modrun-setkeyval\\c\\d", "v", REG_SZ, "ansi", 5);
    show("new, ansi", rc, ROOT L"\\c\\d", L"v");
    if ((rc = RegOpenKeyExW(HKEY_CURRENT_USER, ROOT, 0, KEY_ALL_ACCESS, &root)))
        return printf("open: %ld\n", rc);
    rc = RegSetKeyValueW(root, L"", L"empty", REG_SZ, L"1", 4);
    show("empty name", rc, ROOT, L"empty");
    rc = RegSetKeyValueW(root, NULL, L"none", REG_SZ, L"2", 4);
    show("no name", rc, ROOT, L"none");
    rc = RegSetKeyValueA(root, "", "emptya", REG_SZ, "3", 2);
    show("empty name, ansi", rc, ROOT, L"emptya");
    if (!RegOpenKeyExW(HKEY_CURRENT_USER, ROOT, 0, KEY_READ, &reading)) {
        rc = RegSetKeyValueW(reading, L"e", L"v", REG_SZ, L"below", 12);
        show("below a key for reading", rc, ROOT L"\\e", L"v");
        RegCloseKey(reading);
    }
    RegCloseKey(root);
    printf("clean-up: %ld\n", RegDeleteTreeW(HKEY_CURRENT_USER, ROOT));
    printf("probe done\n");
    return 0;
}
