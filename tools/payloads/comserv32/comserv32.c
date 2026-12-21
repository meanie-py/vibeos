/*
 * comserv32 — WoW64: a 32-bit process can create the in-proc COM servers setup registers.
 *
 * A 32-bit CoCreateInstance loads the server its CLSID's InprocServer32 names under system32,
 * and WoW64 redirects that to syswow64, so a server staged only 64-bit is unloadable from
 * every 32-bit process (cscript/wscript, mshtml's script engines). The closure stages the
 * i386 twin of every [OleControlDlls] module (payload_closure.rs system32_twins); this probe
 * checks the end-to-end result for the script stack: ProgID -> CLSID -> object, and names
 * the file each server was loaded from; its image must be i386 (the syswow64 twin).
 *
 * The LiveCD registers these classes (syssetup's RegistrationPhase2) while the shell is
 * already up, and this is a shell startup program, so it first waits for syssetup's
 * HKLM\SYSTEM\Setup\VibeosRegistrationDone (SYSTEM is outside the WoW64-redirected SOFTWARE
 * tree): before it, every ProgID failed CO_E_CLASSSTRING because none was registered yet.
 *
 * Output: one "[COMSERV32] <progid> ..." line per server, then
 *         "[COMSERV32] done PASS ok=N" or "[COMSERV32] done FAIL ok=N of M".
 */
#define COBJMACROS
#include <windows.h>
#include <objbase.h>
#include <stdio.h>
#include <string.h>

ULONG __cdecl DbgPrint(PCSTR Format, ...);
#define SAY(...) DbgPrint("[COMSERV32] " __VA_ARGS__)

static const struct { const wchar_t *progid; const char *dll; } servers[] = {
    { L"JScript",                    "jscript.dll" },
    { L"VBScript",                   "vbscript.dll" },
    { L"Scripting.FileSystemObject", "scrrun.dll" },
    { L"WScript.Shell",              "wshom.ocx" },
    { L"Msxml2.DOMDocument.3.0",     "msxml3.dll" },
};

/* Same wait as modrun's wait_for_registration, but a timeout is a FAIL: this probe has no
 * case that could pass without the classes. */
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
    SAY("setup registration done after %lums\n", GetTickCount() - t0);
    return 1;
}

int main(void)
{
    int ok = 0, n = sizeof servers / sizeof servers[0];
    if (!wait_for_registration()) {
        SAY("done FAIL setup registration NOT signalled after 600000ms\n");
        return 1;
    }
    HRESULT hr = CoInitializeEx(NULL, COINIT_APARTMENTTHREADED);
    if (FAILED(hr)) {
        SAY("done FAIL CoInitializeEx hr=%08lx\n", (unsigned long)hr);
        return 1;
    }
    for (int i = 0; i < n; i++) {
        CLSID clsid;
        IUnknown *unk = NULL;
        char path[MAX_PATH] = "(not loaded)";
        hr = CLSIDFromProgID(servers[i].progid, &clsid);
        if (FAILED(hr)) {
            SAY("%ls FAIL CLSIDFromProgID hr=%08lx\n", servers[i].progid, (unsigned long)hr);
            continue;
        }
        hr = CoCreateInstance(&clsid, NULL, CLSCTX_INPROC_SERVER, &IID_IUnknown, (void **)&unk);
        HMODULE mod = GetModuleHandleA(servers[i].dll);
        if (mod)
            GetModuleFileNameA(mod, path, sizeof path);
        if (SUCCEEDED(hr) && unk) {
            /* The 32-bit image. GetModuleFileName reports the name the loader was asked
             * for (the registered system32 path); the redirect to syswow64 happens under
             * it at file open, so the name cannot tell the images apart. The machine
             * field can: only the syswow64 twin is an i386 image. */
            WORD machine = 0;
            if (mod) {
                IMAGE_DOS_HEADER *dos = (IMAGE_DOS_HEADER *)mod;
                machine = ((IMAGE_NT_HEADERS *)((BYTE *)mod + dos->e_lfanew))->FileHeader.Machine;
            }
            int wow = machine == IMAGE_FILE_MACHINE_I386;
            SAY("%ls %s hr=%08lx machine=%04x module=%s\n", servers[i].progid,
                wow ? "OK" : "FAIL(not the i386 image)", (unsigned long)hr, machine, path);
            ok += wow;
            IUnknown_Release(unk);
        } else {
            SAY("%ls FAIL CoCreateInstance hr=%08lx module=%s\n", servers[i].progid,
                (unsigned long)hr, path);
        }
    }
    CoUninitialize();
    if (ok == n)
        SAY("done PASS ok=%d\n", ok);
    else
        SAY("done FAIL ok=%d of %d\n", ok, n);
    return ok == n ? 0 : 1;
}
