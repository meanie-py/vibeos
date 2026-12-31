/* cbframe: what a program's registers are when the kernel calls back into it, and whether a stack walk
 * from inside the callback finds the way back through a function whose frame is in rbp (x29 on arm64).
 * amd64 was compared with Windows 11; arm64 is held to the same rule. */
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

ULONG64 seen[11], vectors[64], marked_sp, marked_fp, original_table;
LONG armed;

#ifdef __aarch64__
/* As for amd64, with the frame in x29: the room below it is taken after the prologue, so that only x29
 * leads out of the function. */
void marked(HWND window, void *function);
extern char marked_end[], callback_stub[], callback_stubs[];
__asm__(".text\n.globl marked\n.def marked; .scl 2; .type 32; .endef\n.p2align 2\n.seh_proc marked\nmarked:\n"
        "stp x29, x30, [sp, #-0x60]!\n.seh_save_fplr_x 0x60\nstp x19, x20, [sp, #0x10]\n.seh_save_regp x19, 0x10\n"
        "stp x21, x22, [sp, #0x20]\n.seh_save_regp x21, 0x20\nstp x23, x24, [sp, #0x30]\n.seh_save_regp x23, 0x30\n"
        "stp x25, x26, [sp, #0x40]\n.seh_save_regp x25, 0x40\nstp x27, x28, [sp, #0x50]\n.seh_save_regp x27, 0x50\n"
        "mov x29, sp\n.seh_set_fp\n.seh_endprologue\nsub sp, sp, #0x40\n"
        "adrp x9, marked_sp\nadd x9, x9, :lo12:marked_sp\nmov x10, sp\nstr x10, [x9]\n"
        "adrp x9, marked_fp\nadd x9, x9, :lo12:marked_fp\nstr x29, [x9]\nmov x8, x1\n"
        "mov x1, #0\nmov x2, #1\nmov x3, #1\nmov x4, #200\nmov x5, #100\nmov x6, #0x14\n"
        "mov x19, #0x1919\nmov x20, #0x2020\nmov x21, #0x2121\nmov x22, #0x2222\nmov x23, #0x2323\n"
        "mov x24, #0x2424\nmov x25, #0x2525\nmov x26, #0x2626\nmov x27, #0x2727\nmov x28, #0x2828\n"
        "adrp x9, armed\nadd x9, x9, :lo12:armed\nmov w10, #1\nstr w10, [x9]\nblr x8\nnop\n"
        ".seh_startepilogue\nmov sp, x29\n.seh_set_fp\nldp x27, x28, [sp, #0x50]\n.seh_save_regp x27, 0x50\n"
        "ldp x25, x26, [sp, #0x40]\n.seh_save_regp x25, 0x40\nldp x23, x24, [sp, #0x30]\n.seh_save_regp x23, 0x30\n"
        "ldp x21, x22, [sp, #0x20]\n.seh_save_regp x21, 0x20\nldp x19, x20, [sp, #0x10]\n.seh_save_regp x19, 0x10\n"
        "ldp x29, x30, [sp], #0x60\n.seh_save_fplr_x 0x60\n.seh_endepilogue\nret\n.seh_endproc\n"
        ".globl marked_end\nmarked_end:\n"
        /* One stub for each number: how the dispatcher gets it differs from system to system. */
        ".globl callback_stubs\ncallback_stubs:\n.set n, 0\n.rept 512\nmov x9, #n\nb callback_stub\n.set n, n + 1\n.endr\n"
        ".globl callback_stub\ncallback_stub:\nadrp x10, armed\nadd x10, x10, :lo12:armed\nldr w11, [x10]\n"
        "cmp w11, #1\nb.ne 1f\nmov w11, #2\nstr w11, [x10]\nadrp x10, seen\nadd x10, x10, :lo12:seen\n"
        "stp x19, x20, [x10]\nstp x21, x22, [x10, #0x10]\nstp x23, x24, [x10, #0x20]\nstp x25, x26, [x10, #0x30]\n"
        "stp x27, x28, [x10, #0x40]\nstr x29, [x10, #0x50]\nadrp x10, vectors\nadd x10, x10, :lo12:vectors\n"
        "stp q0, q1, [x10], #0x20\nstp q2, q3, [x10], #0x20\nstp q4, q5, [x10], #0x20\nstp q6, q7, [x10], #0x20\n"
        "stp q8, q9, [x10], #0x20\nstp q10, q11, [x10], #0x20\nstp q12, q13, [x10], #0x20\nstp q14, q15, [x10], #0x20\n"
        "stp q16, q17, [x10], #0x20\nstp q18, q19, [x10], #0x20\nstp q20, q21, [x10], #0x20\nstp q22, q23, [x10], #0x20\n"
        "stp q24, q25, [x10], #0x20\nstp q26, q27, [x10], #0x20\nstp q28, q29, [x10], #0x20\nstp q30, q31, [x10], #0x20\n"
        "1: adrp x10, original_table\nldr x10, [x10, :lo12:original_table]\nldr x10, [x10, x9, lsl #3]\nbr x10\n");
#define PC(c) (c).Pc
#define SP(c) (c).Sp
#define FP(c) (c).Fp
#define ABOVE_FRAME 0x60 /* from marked's x29 to its caller's sp */
#define TO_CALLER(c) ((c).Pc = (c).Lr)
static const char *names[] = {"x19", "x20", "x21", "x22", "x23", "x24", "x25", "x26", "x27", "x28", "x29"};
static ULONG64 put[] = {0x1919, 0x2020, 0x2121, 0x2222, 0x2323, 0x2424, 0x2525, 0x2626, 0x2727, 0x2828, 0};
enum { REGISTERS = 11, FRAME = 10 };
#else
/* marked(window, function): calls SetWindowPos with known values in the registers that a function has to
 * preserve. Its own frame is in rbp. */
void marked(HWND window, void *function);
extern char marked_end[], callback_stub[];
__asm__(".text\n.globl marked\n.def marked; .scl 2; .type 32; .endef\n.seh_proc marked\nmarked:\n"
        "push %rbp\n.seh_pushreg %rbp\npush %rbx\n.seh_pushreg %rbx\npush %rsi\n.seh_pushreg %rsi\n"
        "push %rdi\n.seh_pushreg %rdi\npush %r12\n.seh_pushreg %r12\npush %r13\n.seh_pushreg %r13\n"
        "push %r14\n.seh_pushreg %r14\npush %r15\n.seh_pushreg %r15\n"
        "sub $0x48, %rsp\n.seh_stackalloc 0x48\nlea 0x40(%rsp), %rbp\n.seh_setframe %rbp, 0x40\n"
        ".seh_endprologue\n"
        "mov %rsp, marked_sp(%rip)\nmov %rbp, marked_fp(%rip)\nmov %rdx, %rax\nxor %edx, %edx\n"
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

#define PC(c) (c).Rip
#define SP(c) (c).Rsp
#define FP(c) (c).Rbp
#define ABOVE_FRAME (8 + 64 + 8)
#define TO_CALLER(c) ((c).Rip = *(ULONG64 *)(c).Rsp, (c).Rsp += 8)
static const char *names[] = {"rbx", "rbp", "rsi", "rdi", "r12", "r13", "r14", "r15"};
static ULONG64 put[] = {0xb1b1, 0, 0x5151, 0xd1d1, 0x1212, 0x1313, 0x1414, 0x1515};
enum { REGISTERS = 8, FRAME = 1 };
#endif

static int walked, good, traced;

static void walk(void)
{
    CONTEXT c;
    int i;
    RtlCaptureContext(&c);
    for (i = 0; i < 40 && PC(c); i++) {
        ULONG64 base, frame;
        void *data;
        RUNTIME_FUNCTION *entry = RtlLookupFunctionEntry(PC(c), &base, NULL);
        int here = PC(c) >= (ULONG64)marked && PC(c) < (ULONG64)marked_end;
        if (here) {
            say("walk: frame %d is the caller: sp %s, frame register %s (%#llx, was %#llx)", i,
                SP(c) == marked_sp ? "right" : "WRONG", FP(c) == marked_fp ? "right" : "WRONG",
                FP(c), marked_fp);
            if (SP(c) != marked_sp || FP(c) != marked_fp) return; /* going on would read anywhere */
        }
        if (!entry) {
            TO_CALLER(c);
            continue;
        }
        RtlVirtualUnwind(UNW_FLAG_NHANDLER, base, PC(c), entry, &c, &data, &frame, NULL);
        if (here) {
            good = SP(c) == marked_fp + ABOVE_FRAME && base == (ULONG64)GetModuleHandleA(NULL);
            say("walk: the frame after it: sp %s", good ? "right" : "WRONG");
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

#ifdef __aarch64__
static void *generated;
static int stopped;

static __attribute__((noinline)) void from_generated(void)
{
    void *frames[62];
    USHORT n = RtlCaptureStackBackTrace(0, 62, frames, NULL);
    stopped = n >= 1 && (char *)frames[n - 1] >= (char *)generated && (char *)frames[n - 1] < (char *)generated + 4096;
    say("called from generated code without unwind data: %u frames, %s", n, stopped ? "the last one is that code" : "WRONG");
}

/* A walk ends at code that has no unwind data, as a JIT's may: beyond it everything would be a guess. */
static int ends_at_generated_code(void)
{
    static const unsigned code[] = {0xa9bf7bfd, 0x910003fd, 0xd63f0000, 0xa8c17bfd, 0xd65f03c0};
    /* stp x29, x30, [sp, #-16]!; mov x29, sp; blr x0; ldp x29, x30, [sp], #16; ret */
    generated = VirtualAlloc(NULL, 4096, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE);
    if (!generated) return 0;
    memcpy(generated, code, sizeof code);
    FlushInstructionCache(GetCurrentProcess(), generated, sizeof code);
    ((void (*)(void (*)(void)))generated)(from_generated);
    return stopped;
}
#else
static int ends_at_generated_code(void) { return 1; } /* amd64 takes such code for a leaf function */
#endif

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
    ULONG64 *peb = *(ULONG64 **)((char *)NtCurrentTeb() + 0x60), table[512];
    WNDCLASSA c = {0};
    HMODULE win32u = LoadLibraryA("win32u.dll");
    void *function = win32u ? (void *)GetProcAddress(win32u, "NtUserSetWindowPos") : NULL;
    HWND window;
    int i, others = 0;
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
    for (i = 0; i < 512; i++) table[i] =
#ifdef __aarch64__
        (ULONG64)callback_stubs + 8 * i;
#else
        (ULONG64)callback_stub;
#endif
    original_table = peb[0x58 / 8];
    peb[0x58 / 8] = (ULONG64)table;
    marked(window, function);
    peb[0x58 / 8] = original_table;
    put[FRAME] = marked_fp;
    if (armed != 2) say("no callback came");
    for (i = 0; i < REGISTERS; i++) {
        say("in the callback %s = %#llx: %s", names[i], seen[i],
            seen[i] == put[i] ? "the caller's" : seen[i] ? "another value" : "zero");
        others += i != FRAME && seen[i];
    }
    for (i = 0; i < 64; i++) others += vectors[i] != 0; /* noted on arm64 only */
    say("in the callback %d other registers aren't zero", others);
    good = good && traced && armed == 2 && seen[FRAME] == marked_fp && !others;
    if (!ends_at_generated_code()) good = 0;
    say("done VERDICT=%s", good ? "PASS" : "FAIL");
    return !good;
}
