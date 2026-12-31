/* cbframe: what a program's registers are when the kernel calls back into it, and whether a stack walk
 * from inside the callback finds the way back through a function whose frame is in rbp. */
#include <windows.h>
#include <stdarg.h>
#include <stdio.h>
#include <string.h>

static void say(const char *fmt, ...)
{
    char b[600];
    va_list ap;
    int n = snprintf(b, sizeof b, "[CBFRAME] ");
    va_start(ap, fmt);
    vsnprintf(b + n, sizeof b - n - 2, fmt, ap);
    va_end(ap);
    strcat(b, "\n");
    OutputDebugStringA(b);
    printf("%s", b);
    fflush(stdout);
}

/* marked(window, function): calls SetWindowPos with known values in the registers that a function has to
 * preserve. Its own frame is in rbp. */
void marked(HWND window, void *function);
extern char marked_end[], callback_stub[];
ULONG64 seen[9], marked_rsp, marked_rbp, original_table;
LONG armed;
__asm__(".text\n.globl marked\n.def marked; .scl 2; .type 32; .endef\n.seh_proc marked\nmarked:\n"
        "push %rbp\n.seh_pushreg %rbp\npush %rbx\n.seh_pushreg %rbx\npush %rsi\n.seh_pushreg %rsi\n"
        "push %rdi\n.seh_pushreg %rdi\npush %r12\n.seh_pushreg %r12\npush %r13\n.seh_pushreg %r13\n"
        "push %r14\n.seh_pushreg %r14\npush %r15\n.seh_pushreg %r15\n"
        "sub $0x48, %rsp\n.seh_stackalloc 0x48\nlea 0x40(%rsp), %rbp\n.seh_setframe %rbp, 0x40\n"
        ".seh_endprologue\n"
        "mov %rsp, marked_rsp(%rip)\nmov %rbp, marked_rbp(%rip)\nmov %rdx, %rax\nxor %edx, %edx\n"
        "mov $1, %r8d\nmov $1, %r9d\nmovl $200, 0x20(%rsp)\nmovl $100, 0x28(%rsp)\nmovl $0x14, 0x30(%rsp)\n"
        "mov $0xb1b1, %ebx\nmov $0x5151, %esi\nmov $0xd1d1, %edi\nmov $0x1212, %r12d\nmov $0x1313, %r13d\n"
        "mov $0x1414, %r14d\nmov $0x1515, %r15d\nmovl $1, armed(%rip)\ncall *%rax\nnop\n"
        "lea 8(%rbp), %rsp\npop %r15\npop %r14\npop %r13\npop %r12\npop %rdi\npop %rsi\npop %rbx\npop %rbp\n"
        "ret\n.globl marked_end\nmarked_end:\n.seh_endproc\n"
        /* Stands for every function of the kernel's callback table: notes the registers, goes on to the
         * real one. The function's number is in the dispatcher's frame. */
        ".globl callback_stub\ncallback_stub:\n"
        "cmpl $1, armed(%rip)\njne 1f\nmovl $2, armed(%rip)\n"
        "mov %rbx, seen(%rip)\nmov %rbp, seen+8(%rip)\nmov %rsi, seen+16(%rip)\nmov %rdi, seen+24(%rip)\n"
        "mov %r12, seen+32(%rip)\nmov %r13, seen+40(%rip)\nmov %r14, seen+48(%rip)\nmov %r15, seen+56(%rip)\n"
        "1: mov 0x34(%rsp), %eax\nmov original_table(%rip), %r10\njmp *(%r10,%rax,8)\n");

static int walked, good, traced;

static void walk(void)
{
    CONTEXT c;
    int i;
    RtlCaptureContext(&c);
    for (i = 0; i < 40 && c.Rip; i++) {
        ULONG64 base, frame;
        void *data;
        RUNTIME_FUNCTION *entry = RtlLookupFunctionEntry(c.Rip, &base, NULL);
        int here = c.Rip >= (ULONG64)marked && c.Rip < (ULONG64)marked_end;
        if (here) {
            say("walk: frame %d is the caller: rsp %s, rbp %s (%#llx, was %#llx)", i,
                c.Rsp == marked_rsp ? "right" : "WRONG", c.Rbp == marked_rbp ? "right" : "WRONG",
                c.Rbp, marked_rbp);
            if (c.Rsp != marked_rsp || c.Rbp != marked_rbp) return; /* going on would read anywhere */
        }
        if (!entry) {
            c.Rip = *(ULONG64 *)c.Rsp;
            c.Rsp += 8;
            continue;
        }
        RtlVirtualUnwind(UNW_FLAG_NHANDLER, base, c.Rip, entry, &c, &data, &frame, NULL);
        if (here) {
            good = c.Rsp == marked_rbp + 8 + 64 + 8 && base == (ULONG64)GetModuleHandleA(NULL);
            say("walk: the frame after it: rsp %s", good ? "right" : "WRONG");
            return;
        }
    }
    say("walk: the caller wasn't found");
}

/* The same way back with the system's own walk: the caller's frame, then the one that called it. */
static void trace(void)
{
    void *frames[62];
    USHORT i, n = RtlCaptureStackBackTrace(0, 62, frames, NULL);
    ULONG64 base;
    for (i = 0; i + 1 < n; i++)
        if ((ULONG64)frames[i] >= (ULONG64)marked && (ULONG64)frames[i] < (ULONG64)marked_end) {
            traced = RtlLookupFunctionEntry((ULONG64)frames[i + 1], &base, NULL) &&
                     base == (ULONG64)GetModuleHandleA(NULL);
            break;
        }
    say("RtlCaptureStackBackTrace: %u frames, the caller and the one before it %s", n, traced ? "found" : "NOT found");
}

static LRESULT CALLBACK procedure(HWND window, UINT message, WPARAM w, LPARAM l)
{
    if (message == WM_WINDOWPOSCHANGING && armed && !walked) {
        walked = 1;
        walk();
        trace();
    }
    return DefWindowProcA(window, message, w, l);
}

int main(void)
{
    static const char *names[] = {"rbx", "rbp", "rsi", "rdi", "r12", "r13", "r14", "r15"};
    ULONG64 *peb = *(ULONG64 **)((char *)NtCurrentTeb() + 0x60), table[512];
    ULONG64 put[] = {0xb1b1, 0, 0x5151, 0xd1d1, 0x1212, 0x1313, 0x1414, 0x1515};
    WNDCLASSA c = {0};
    HMODULE win32u = LoadLibraryA("win32u.dll");
    void *function = win32u ? (void *)GetProcAddress(win32u, "NtUserSetWindowPos") : NULL;
    HWND window;
    int i;
    if (!function) function = (void *)SetWindowPos;
    c.lpfnWndProc = procedure;
    c.hInstance = GetModuleHandleA(NULL);
    c.lpszClassName = "cbframe";
    RegisterClassA(&c);
    window = CreateWindowExA(0, "cbframe", "", WS_POPUP, 0, 0, 50, 50, NULL, NULL, c.hInstance, NULL);
    if (!window) {
        say("no window: %lu", GetLastError());
        say("done VERDICT=FAIL");
        return 1;
    }
    for (i = 0; i < 512; i++) table[i] = (ULONG64)callback_stub;
    original_table = peb[0x58 / 8];
    peb[0x58 / 8] = (ULONG64)table;
    marked(window, function);
    peb[0x58 / 8] = original_table;
    put[1] = marked_rbp;
    if (armed != 2) say("no callback came");
    for (i = 0; i < 8; i++)
        say("in the callback %s = %#llx: %s", names[i], seen[i],
            seen[i] == put[i] ? "the caller's" : seen[i] ? "another value" : "zero");
    good = good && traced && armed == 2 && seen[1] == marked_rbp;
    say("done VERDICT=%s", good ? "PASS" : "FAIL");
    return !good;
}
