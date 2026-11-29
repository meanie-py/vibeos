/* uilang — what Get{Thread,User}PreferredUILanguages report for each flag set: the size
 * query, the list itself (NULs shown as |) and the size reported for buffers 1-3 units
 * short. Written for kernel32's locale.c:7064 (2026-11-29): with flags 0 and a short buffer
 * Windows reports the MUI_LANGUAGE_ID size (6) where we report the name form's (7), and
 * Wine marks the check todo_wine too. Windows 11's answers go in uilang.win11.txt.
 *   uilang.exe
 */
#include <windows.h>
#include <stdio.h>

#define MUI_LANGUAGE_ID 0x4
#define MUI_LANGUAGE_NAME 0x8
#undef MUI_UI_FALLBACK
#define MUI_UI_FALLBACK 0x30

typedef BOOL (WINAPI *fn_t)(DWORD, PULONG, PZZWSTR, PULONG);

static void dump(const char *api, fn_t f, DWORD flags)
{
    WCHAR buf[256];
    ULONG count = 0, size = 0, need, i;
    BOOL ret;

    SetLastError(0xdeadbeef);
    ret = f(flags, &count, NULL, &size);
    printf("%s flags=0x%02lx query: ret=%d err=%lu count=%lu size=%lu\n", api, flags, ret, GetLastError(), count, size);
    need = size;
    count = 0; size = 256;
    memset(buf, 0x5a, sizeof(buf));
    ret = f(flags, &count, buf, &size);
    printf("%s flags=0x%02lx full: ret=%d count=%lu size=%lu list=", api, flags, ret, count, size);
    for (i = 0; ret && i < size; i++) {
        if (buf[i]) printf("%c", (char)buf[i]); else printf("|");
    }
    printf("\n");
    for (i = 1; i <= 3 && i <= need; i++) {
        count = 0; size = need - i;
        SetLastError(0xdeadbeef);
        ret = f(flags, &count, buf, &size);
        printf("%s flags=0x%02lx short(need-%lu=%lu): ret=%d err=%lu size=%lu\n", api, flags, i, need - i, ret, GetLastError(), size);
    }
}

int main(void)
{
    HMODULE k32 = GetModuleHandleW(L"kernel32.dll");
    fn_t thread = (fn_t)GetProcAddress(k32, "GetThreadPreferredUILanguages");
    fn_t user = (fn_t)(void *)GetProcAddress(k32, "GetUserPreferredUILanguages");
    DWORD flags[] = { 0, MUI_LANGUAGE_ID, MUI_LANGUAGE_NAME, MUI_UI_FALLBACK, MUI_LANGUAGE_ID | MUI_UI_FALLBACK };
    int i;

    if (!thread || !user) { printf("missing exports\n"); return 1; }
    for (i = 0; i < 5; i++) dump("thread", thread, flags[i]);
    for (i = 0; i < 3; i++) dump("user", user, flags[i]);
    return 0;
}
