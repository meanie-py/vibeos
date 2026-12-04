/* modrun probe: msctf's language-bar manager (CLangBarMgr), shipping Rust against the
 * pre-flip C.
 *
 * Staged twice: as msctf_c.exe it loads msctf_c.dll (the C oracle) from its directory, as
 * msctf_probe.exe the system msctf.dll. Values only, so the runs diff byte for byte.
 *
 * Why this exists: CLangBarMgr derives cicero's ITfLangBarMgr_P (cicutb.h), an interface
 * declared in C++ with no IDL. cppapp laid it out with no vtable and put a class-own
 * `__vtbl` at offset 0, so the pointer TF_CreateLangBarMgr hands out had an unset vptr and
 * the first call through it jumped to 0. Nothing at boot asks for a language-bar manager,
 * so smoke never saw it. Covered: creation, QueryInterface for each interface the class
 * answers (and one it refuses), identity across them, AddRef/Release counts, and the
 * read-only status calls. Nothing is shown or changed. */
#define COBJMACROS
#include <windows.h>
#include <msctf.h>
#include <stdio.h>

static const IID IID_ITfLangBarMgr_P_ = {0xD72C0FA9, 0xADD5, 0x4AF0, {0x87, 0x06, 0x4F, 0xA9, 0xAE, 0x3E, 0x2E, 0xFF}};
typedef HRESULT(WINAPI *CREATE)(ITfLangBarMgr **);

int main(void)
{
    WCHAR self[MAX_PATH];
    DWORD len = GetModuleFileNameW(NULL, self, MAX_PATH);
    HMODULE dll;
    if (len > 6 && !lstrcmpiW(self + len - 6, L"_c.exe"))
    {
        lstrcpyW(self + len - 4, L".dll");
        dll = LoadLibraryW(self);
    }
    else
        dll = LoadLibraryW(L"msctf.dll");
    if (!dll)
    {
        printf("LoadLibrary failed %lu\n", GetLastError());
        return 1;
    }
    CREATE create = (CREATE)GetProcAddress(dll, "TF_CreateLangBarMgr");
    if (!create)
    {
        printf("no TF_CreateLangBarMgr\n");
        return 1;
    }
    ITfLangBarMgr *mgr = NULL;
    HRESULT hr = create(&mgr);
    printf("create %08lx %s\n", (unsigned long)hr, mgr ? "obj" : "null");
    if (FAILED(hr) || !mgr)
        return 1;
    printf("addref %lu\n", ITfLangBarMgr_AddRef(mgr));
    printf("release %lu\n", ITfLangBarMgr_Release(mgr));

    const struct { const char *name; const IID *iid; } ifaces[] = {
        {"IUnknown", &IID_IUnknown},
        {"ITfLangBarMgr", &IID_ITfLangBarMgr},
        {"ITfLangBarMgr_P", &IID_ITfLangBarMgr_P_},
        {"ITfThreadMgr", &IID_ITfThreadMgr},
    };
    for (unsigned i = 0; i < sizeof(ifaces) / sizeof(ifaces[0]); i++)
    {
        void *p = NULL;
        hr = ITfLangBarMgr_QueryInterface(mgr, ifaces[i].iid, &p);
        printf("qi %s %08lx %s\n", ifaces[i].name, (unsigned long)hr,
               !p ? "null" : p == (void *)mgr ? "same" : "other");
        if (p)
            printf("qi %s release %lu\n", ifaces[i].name, IUnknown_Release((IUnknown *)p));
    }

    DWORD flags = 0xDEADBEEF;
    hr = ITfLangBarMgr_GetShowFloatingStatus(mgr, &flags);
    printf("floating %08lx %08lx\n", (unsigned long)hr, (unsigned long)flags);
    hr = ITfLangBarMgr_GetShowFloatingStatus(mgr, NULL);
    printf("floating-null %08lx\n", (unsigned long)hr);
    DWORD tid = 0xDEADBEEF;
    hr = ITfLangBarMgr_GetThreadLangBarItemMgr(mgr, GetCurrentThreadId(), NULL, &tid);
    printf("itemmgr-null %08lx\n", (unsigned long)hr);

    printf("final release %lu\n", ITfLangBarMgr_Release(mgr));
    printf("probe done\n");
    return 0;
}
