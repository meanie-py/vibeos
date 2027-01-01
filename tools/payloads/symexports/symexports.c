/*
 * symexports -- dbghelp knows a DLL's exported names at the addresses where they are.
 *
 * Every export of some loaded DLLs is looked up by name and compared with the address that the export
 * table in memory gives (forwarders left out: their address is a string's). Then copies of a small DLL with
 * a damaged export table are loaded: whatever dbghelp makes of them, the program goes on, and the names
 * that are still sound are found.
 */
#include <windows.h>
#include <dbghelp.h>
#include <stdio.h>

ULONG __cdecl DbgPrint(const char *Format, ...);
#define SAY(...) do { DbgPrint("[SYMEXPORTS] " __VA_ARGS__); printf("[SYMEXPORTS] " __VA_ARGS__); fflush(stdout); } while (0)

static int failures;

static BOOL find(const char *name, DWORD64 *address)
{
    union { SYMBOL_INFO info; char room[sizeof(SYMBOL_INFO) + 512]; } symbol;
    ZeroMemory(&symbol, sizeof(symbol));
    symbol.info.SizeOfStruct = sizeof(SYMBOL_INFO);
    symbol.info.MaxNameLen = 511;
    if (!SymFromName(GetCurrentProcess(), name, &symbol.info))
        return FALSE;
    *address = symbol.info.Address;
    return TRUE;
}

static IMAGE_NT_HEADERS *headers(const BYTE *image)
{
    return (IMAGE_NT_HEADERS *)(image + ((const IMAGE_DOS_HEADER *)image)->e_lfanew);
}

static void check_module(const WCHAR *name)
{
    HMODULE module = LoadLibraryW(name);
    const BYTE *image = (const BYTE *)module;
    WCHAR path[MAX_PATH];
    char module_name[64], full[600];
    IMAGEHLP_MODULE64 info;
    IMAGE_DATA_DIRECTORY where;
    const IMAGE_EXPORT_DIRECTORY *exports;
    const DWORD *functions, *names;
    const WORD *ordinals;
    DWORD i, size, checked = 0, missing = 0, wrong = 0;
    DWORD64 address;

    if (!module || !GetModuleFileNameW(module, path, MAX_PATH))
    {
        SAY("FAIL %S isn't there, error %lu\n", name, GetLastError());
        failures++;
        return;
    }
    where = headers(image)->OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_EXPORT];
    size = headers(image)->OptionalHeader.SizeOfImage;
    exports = (const IMAGE_EXPORT_DIRECTORY *)(image + where.VirtualAddress);
    functions = (const DWORD *)(image + exports->AddressOfFunctions);
    names = (const DWORD *)(image + exports->AddressOfNames);
    ordinals = (const WORD *)(image + exports->AddressOfNameOrdinals);

    WideCharToMultiByte(CP_ACP, 0, name, -1, module_name, sizeof(module_name), NULL, NULL);
    if (strchr(module_name, '.'))
        *strchr(module_name, '.') = 0;
    if (!SymLoadModuleExW(GetCurrentProcess(), NULL, path, NULL, (DWORD64)(ULONG_PTR)image, size, NULL, 0))
    {
        SAY("FAIL %s: SymLoadModuleEx, error %lu\n", module_name, GetLastError());
        failures++;
        return;
    }
    for (i = 0; i < exports->NumberOfNames; i++)
    {
        DWORD rva = functions[ordinals[i]];
        if (rva - where.VirtualAddress < where.Size)
            continue;
        checked++;
        snprintf(full, sizeof(full), "%s!%s", module_name, (const char *)(image + names[i]));
        if (!find(full, &address))
        {
            if (missing++ < 3)
                SAY("%s not found, error %lu\n", full, GetLastError());
        }
        else if (address != (ULONG_PTR)image + rva)
        {
            if (wrong++ < 3)
                SAY("%s at %I64x, not %I64x\n", full, address, (DWORD64)(ULONG_PTR)image + rva);
        }
    }
    ZeroMemory(&info, sizeof(info));
    info.SizeOfStruct = sizeof(info);
    SymGetModuleInfo64(GetCurrentProcess(), (DWORD64)(ULONG_PTR)image, &info);
    SAY("%s %s: base %I64x, symbol type %d, %lu exports, %lu not found, %lu elsewhere\n", missing || wrong || !checked ? "FAIL" : "ok",
        module_name, (DWORD64)(ULONG_PTR)image, info.SymType, checked, missing, wrong);
    failures += missing || wrong || !checked;
    SymUnloadModule64(GetCurrentProcess(), (DWORD64)(ULONG_PTR)image);
}

/* Where `rva` is in the file. */
static DWORD offset_of(const BYTE *file, DWORD rva)
{
    IMAGE_NT_HEADERS *nt = headers(file);
    IMAGE_SECTION_HEADER *section = IMAGE_FIRST_SECTION(nt);
    WORD i;
    for (i = 0; i < nt->FileHeader.NumberOfSections; i++)
        if (rva - section[i].VirtualAddress < section[i].SizeOfRawData)
            return rva - section[i].VirtualAddress + section[i].PointerToRawData;
    return 0;
}

static void damaged(void)
{
    static const char *what[] = {"nothing", "an ordinal", "the number of names", "the number of functions",
                                 "the functions' place", "a name's place"};
    const DWORD64 base = 0x7ff612340000;
    WCHAR path[MAX_PATH], copy[MAX_PATH];
    char last[128];
    DWORD size, got, kind, error;
    HANDLE h;
    BYTE *good, *file;

    GetSystemDirectoryW(path, MAX_PATH);
    lstrcatW(path, L"\\version.dll");
    /* vibeOS' live CD can't be written to; its test disk has this folder. */
    lstrcpyW(copy, L"C:\\TEMP\\");
    if (GetFileAttributesW(copy) == INVALID_FILE_ATTRIBUTES)
        GetTempPathW(MAX_PATH, copy);
    lstrcatW(copy, L"symexp.dll");
    h = CreateFileW(path, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_DELETE, NULL, OPEN_EXISTING, 0, NULL);
    size = GetFileSize(h, NULL);
    good = malloc(size);
    file = malloc(size);
    if (h == INVALID_HANDLE_VALUE || !good || !file || !ReadFile(h, good, size, &got, NULL) || got != size)
    {
        SAY("FAIL version.dll can't be read, error %lu\n", GetLastError());
        failures++;
        return;
    }
    CloseHandle(h);
    for (kind = 0; kind < ARRAYSIZE(what); kind++)
    {
        IMAGE_EXPORT_DIRECTORY *exports;
        IMAGE_SECTION_HEADER *section;
        DWORD64 loaded, address = 0;
        DWORD expected;
        BOOL found;

        memcpy(file, good, size);
        section = IMAGE_FIRST_SECTION(headers(file));
        exports = (void *)(file + offset_of(file, headers(file)->OptionalHeader.DataDirectory[0].VirtualAddress));
        /* The last name, which the damage to the first one doesn't touch. */
        lstrcpynA(last, (char *)file + offset_of(file, ((DWORD *)(file + offset_of(file, exports->AddressOfNames)))[exports->NumberOfNames - 1]), sizeof(last));
        expected = ((DWORD *)(file + offset_of(file, exports->AddressOfFunctions)))[((WORD *)(file + offset_of(file, exports->AddressOfNameOrdinals)))[exports->NumberOfNames - 1]];
        switch (kind)
        {
        case 1: *(WORD *)(file + offset_of(file, exports->AddressOfNameOrdinals)) = 0xffff; break;
        case 2: exports->NumberOfNames = 0x10000000; break;
        case 3: exports->NumberOfFunctions = 0x10000000; break;
        case 4: exports->AddressOfFunctions = section->VirtualAddress + section->SizeOfRawData - 4; break;
        case 5: *(DWORD *)(file + offset_of(file, exports->AddressOfNames)) = 0x7ffffff0; break;
        }
        h = CreateFileW(copy, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
        if (h == INVALID_HANDLE_VALUE || !WriteFile(h, file, size, &got, NULL) || got != size)
        {
            SAY("FAIL %S can't be written, error %lu\n", copy, GetLastError());
            failures++;
            return;
        }
        CloseHandle(h);
        SetLastError(0);
        loaded = SymLoadModuleExW(GetCurrentProcess(), NULL, copy, NULL, base, headers(file)->OptionalHeader.SizeOfImage, NULL, 0);
        error = GetLastError();
        found = find(last, &address);
        SAY("damaged: %s: loaded %d (error %lu), %s %s at %I64x, in the file %lx\n", what[kind], loaded != 0, error, last,
            found ? "found" : "not found", address ? address - base : 0, expected);
        /* With only the first name or its ordinal damaged the others count. */
        if ((kind < 2 || kind == 5) && (!found || address != base + expected))
        {
            SAY("FAIL that name should be there\n");
            failures++;
        }
        if (loaded)
            SymUnloadModule64(GetCurrentProcess(), base);
    }
    DeleteFileW(copy);
}

int main(void)
{
    static const WCHAR *const modules[] = {L"ntdll.dll", L"kernel32.dll", L"version.dll", L"advapi32.dll"};
    DWORD i;

    /* The export tables and nothing else: no symbol files are looked for. */
    SymSetOptions(SYMOPT_PUBLICS_ONLY | SYMOPT_FAIL_CRITICAL_ERRORS | SYMOPT_NO_PROMPTS);
    if (!SymInitialize(GetCurrentProcess(), "C:\\nothing", FALSE))
    {
        SAY("FAIL SymInitialize, error %lu\n", GetLastError());
        failures++;
    }
    for (i = 0; i < ARRAYSIZE(modules); i++)
        check_module(modules[i]);
    damaged();
    SymCleanup(GetCurrentProcess());
    SAY("done VERDICT=%s failures=%d\n", failures ? "FAIL" : "PASS", failures);
    return failures;
}
