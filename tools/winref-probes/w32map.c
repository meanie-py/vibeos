/* Map every win32k service: name (from win32u.dll's stub `mov eax, imm32`) and what the
 * syscall returns when GUI conversion fails (ClientThreadSetup callback failed, no user32). */
#include <windows.h>
#include <stdio.h>
typedef LONG (NTAPI *PFN_CBRET)(PVOID, ULONG, LONG);
static PFN_CBRET pNtCallbackReturn;
static volatile LONG g_calls;
static LONG WINAPI Veh(EXCEPTION_POINTERS *e) { (void)e; g_calls++; pNtCallbackReturn(NULL, 0, (LONG)0xdeadbeef); return EXCEPTION_CONTINUE_SEARCH; }
__attribute__((naked)) static ULONG_PTR RawSyscall(ULONG n)
{
    __asm__ volatile("mov %ecx, %eax\n xor %ecx, %ecx\n xor %edx, %edx\n xor %r8d, %r8d\n xor %r9d, %r9d\n mov %rcx, %r10\n syscall\n ret\n");
}
static const char *names[0x1000];
int main(void)
{
    pNtCallbackReturn = (PFN_CBRET)GetProcAddress(GetModuleHandleA("ntdll.dll"), "NtCallbackReturn");
    HMODULE m = LoadLibraryExA("win32u.dll", NULL, DONT_RESOLVE_DLL_REFERENCES);
    if (!m) { printf("no win32u\n"); return 1; }
    BYTE *b = (BYTE *)m;
    IMAGE_NT_HEADERS *nt = (IMAGE_NT_HEADERS *)(b + ((IMAGE_DOS_HEADER *)b)->e_lfanew);
    IMAGE_EXPORT_DIRECTORY *ex = (IMAGE_EXPORT_DIRECTORY *)(b + nt->OptionalHeader.DataDirectory[0].VirtualAddress);
    DWORD *fn = (DWORD *)(b + ex->AddressOfFunctions), *nm = (DWORD *)(b + ex->AddressOfNames);
    WORD *ord = (WORD *)(b + ex->AddressOfNameOrdinals);
    ULONG max = 0;
    for (DWORD i = 0; i < ex->NumberOfNames; i++) {
        BYTE *p = b + fn[ord[i]];
        if (p[0] == 0x4c && p[1] == 0x8b && p[2] == 0xd1 && p[3] == 0xb8) {
            ULONG n = *(ULONG *)(p + 4);
            if (n >= 0x1000 && n < 0x2000) { names[n - 0x1000] = (const char *)(b + nm[i]); if (n > max) max = n; }
        }
    }
    printf("max=0x%lx w32ti=%p user32=%p\n", max, (void *)__readgsqword(0x78), (void *)GetModuleHandleA("user32.dll"));
    AddVectoredExceptionHandler(TRUE, Veh);
    for (ULONG n = 0x1000; n <= max + 2; n++) {
        LONG before = g_calls;
        ULONG_PTR r = RawSyscall(n);
        printf("M %04lx %08lx %ld %s\n", n, (ULONG)r, g_calls - before, names[n - 0x1000] ? names[n - 0x1000] : "-");
    }
    printf("end w32ti=%p\n", (void *)__readgsqword(0x78));
    return 0;
}
