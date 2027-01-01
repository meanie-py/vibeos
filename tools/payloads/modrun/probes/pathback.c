/*
 * PathAddBackslash at the edge of MAX_PATH: what it returns, the last place it wrote to and whether the
 * backslash is there. Prints the same lines on Windows 11 (`vibeos-cli winref run`).
 */
#include <windows.h>
#include <shlwapi.h>
#include <stdio.h>
#include <wchar.h>
int main(void)
{
    static WCHAR w[400]; static char a[400]; int n, i;
    setvbuf(stdout, NULL, _IONBF, 0);
    for (n = 256; n <= 262; n++) {
        WCHAR *r; char *s; int fw = -1, fa = -1;
        for (i = 0; i < 400; i++) { w[i] = 0x7e; a[i] = 0x7e; }
        for (i = 0; i < n; i++) { w[i] = 'x'; a[i] = 'x'; }
        w[n] = 0; a[n] = 0;
        r = PathAddBackslashW(w); s = PathAddBackslashA(a);
        for (i = 0; i < 400; i++) { if (w[i] != 0x7e) fw = i; if (a[i] != 0x7e) fa = i; }
        printf("%d: W ret=%d last=%d added=%d | A ret=%d last=%d added=%d\n", n, r ? (int)(r - w) : -1, fw, w[n] == '\\', s ? (int)(s - a) : -1, fa, a[n] == '\\');
    }
    for (n = 259; n <= 260; n++) {
        for (i = 0; i < n; i++) { w[i] = 'x'; a[i] = 'x'; }
        w[n-1] = '\\'; a[n-1] = '\\'; w[n] = 0; a[n] = 0;
        { WCHAR *r = PathAddBackslashW(w); char *s = PathAddBackslashA(a); printf("%d with one: W ret=%d A ret=%d\n", n, r ? (int)(r - w) : -1, s ? (int)(s - a) : -1); }
    }
    printf("probe done\n");
    return 0;
}
