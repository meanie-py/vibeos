/*
 * comclasses32: which registered COM classes can a 32-bit process load?
 *
 * Walks HKEY_CLASSES_ROOT\CLSID as COM does, loads each class's InprocServer32 and asks it for
 * the class object. Run on native i386 and under WoW64 with the same exe; a class that only
 * native lists or loads is what WoW64 is missing. A measurement, so it has no pass verdict:
 * tools/payloads/comclasses32/compare.py reads two runs.
 *
 * Output: "[COMCLASSES] {clsid} load=<error> class=<hr> <server>" per class, then
 *         "[COMCLASSES] done classes=N servers=N loaded=N created=N".
 */
#include <windows.h>
#include <objbase.h>
#include <stdio.h>

ULONG __cdecl DbgPrint(PCSTR Format, ...);
#define SAY(...) DbgPrint("[COMCLASSES] " __VA_ARGS__)

typedef HRESULT (WINAPI *GET_CLASS)(REFCLSID, REFIID, void **);
static const IID iid_factory = { 1, 0, 0, { 0xC0, 0, 0, 0, 0, 0, 0, 0x46 } };

/* Setup registers the classes while the shell is already up (see comserv32.c). */
static int wait_for_registration(void)
{
    DWORD done = 0, cb = sizeof done, t0 = GetTickCount();
    while (RegGetValueA(HKEY_LOCAL_MACHINE, "SYSTEM\\Setup", "VibeosRegistrationDone", RRF_RT_REG_DWORD, NULL,
                        &done, &cb) != ERROR_SUCCESS || !done) {
        if (GetTickCount() - t0 > 600000)
            return 0;
        cb = sizeof done;
        Sleep(500);
    }
    return 1;
}

int main(void)
{
    unsigned classes = 0, servers = 0, loaded = 0, created = 0;
    HKEY root;
    DWORD i;
    char name[128];

    if (!wait_for_registration()) {
        SAY("done FAIL setup registration not signalled\n");
        return 1;
    }
    SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOOPENFILEERRORBOX | SEM_NOGPFAULTERRORBOX);
    CoInitializeEx(NULL, COINIT_APARTMENTTHREADED);
    if (RegOpenKeyExA(HKEY_CLASSES_ROOT, "CLSID", 0, KEY_READ, &root) != ERROR_SUCCESS) {
        SAY("done FAIL no CLSID key\n");
        return 1;
    }
    for (i = 0; RegEnumKeyA(root, i, name, sizeof name) == ERROR_SUCCESS; i++) {
        char key[160], raw[MAX_PATH] = "", path[MAX_PATH] = "";
        LONG cb = sizeof raw;
        WCHAR wide[64];
        CLSID clsid;
        HMODULE dll;
        GET_CLASS get;
        IUnknown *factory = NULL;
        DWORD error = 0;
        HRESULT hr = E_FAIL;

        MultiByteToWideChar(CP_ACP, 0, name, -1, wide, 64);
        if (FAILED(CLSIDFromString(wide, &clsid)))
            continue;
        classes++;
        snprintf(key, sizeof key, "%s\\InprocServer32", name);
        if (RegQueryValueA(root, key, raw, &cb) != ERROR_SUCCESS || !raw[0]) {
            SAY("%s no-inproc-server\n", name);
            continue;
        }
        servers++;
        ExpandEnvironmentStringsA(raw, path, sizeof path);
        /* Named first, so that a server that crashes the process is the last one named. */
        SAY("%s trying %s\n", name, path);
        SetLastError(0);
        dll = LoadLibraryExA(path, NULL, LOAD_WITH_ALTERED_SEARCH_PATH);
        if (!dll)
            error = GetLastError();
        else {
            loaded++;
            get = (GET_CLASS)(void *)GetProcAddress(dll, "DllGetClassObject");
            hr = get ? get(&clsid, &iid_factory, (void **)&factory) : TYPE_E_DLLFUNCTIONNOTFOUND;
            if (SUCCEEDED(hr) && factory) {
                created++;
                factory->lpVtbl->Release(factory);
            }
        }
        SAY("%s load=%lu class=%08lx %s\n", name, error, (unsigned long)hr, path);
    }
    SAY("done classes=%u servers=%u loaded=%u created=%u\n", classes, servers, loaded, created);
    return 0;
}
