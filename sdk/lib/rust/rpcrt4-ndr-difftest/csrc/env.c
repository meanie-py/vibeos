/* What ndr_marshall.c and ndr_marshall.rs call outside themselves, shared by both sides so the
 * NDR engine under grade is the only thing that differs. Plain host C (no Windows headers):
 * the host profile defines __stdcall away, so every call here is cdecl on i686 too. */
#include <setjmp.h>
#include <stdio.h>
#include <stdlib.h>

static jmp_buf *ndr_jmp;
static unsigned long ndr_raised;

/* Run fn(arg) with RpcRaiseException routed back here. Returns 0, or the raised status.
 * The longjmp crosses ndr_marshall's frames, C or Rust; none of them owns a destructor. */
unsigned long ndr_try(void (*fn)(void *), void *arg)
{
    jmp_buf here, *outer = ndr_jmp;
    ndr_jmp = &here;
    if (setjmp(here)) {
        ndr_jmp = outer;
        return ndr_raised ? ndr_raised : 1;
    }
    fn(arg);
    ndr_jmp = outer;
    return 0;
}

void RpcRaiseException(long status)
{
    if (!ndr_jmp) {
        fprintf(stderr, "rpcrt4-ndr-difftest: RpcRaiseException(%ld) outside ndr_try\n", status);
        abort();
    }
    ndr_raised = (unsigned long)status;
    longjmp(*ndr_jmp, 1);
}

int lstrlenW(const unsigned short *s)
{
    int n = 0;
    if (!s) return 0;
    while (s[n]) n++;
    return n;
}

/* Debug output: dropped on both sides (the Rust TRACE/ERR macros are no-ops here). */
int ros_dbg_log(void) { return 0; }
const char *wine_dbg_sprintf(const char *fmt, ...) { (void)fmt; return ""; }
const char *wine_dbgstr_an(const char *s, int n) { (void)s; (void)n; return ""; }
const char *wine_dbgstr_wn(const void *s, int n) { (void)s; (void)n; return ""; }

void _assert(const char *expr, const char *file, unsigned line)
{
    fprintf(stderr, "rpcrt4-ndr-difftest: C assert %s at %s:%u\n", expr, file, line);
    abort();
}

/* Outside every graded case: reaching one is a harness bug, so it is loud. */
#define TRAP(name) void name(void) { fprintf(stderr, "rpcrt4-ndr-difftest: unmodeled call reached: " #name "\n"); abort(); }
TRAP(NDRCContextMarshall) TRAP(NDRCContextUnmarshall) TRAP(NDRSContextMarshall2)
TRAP(NDRSContextUnmarshall2) TRAP(NdrFullPointerFree) TRAP(NdrFullPointerInsertRefId)
TRAP(NdrFullPointerQueryPointer) TRAP(NdrFullPointerQueryRefId)
TRAP(NdrInterfacePointerBufferSize) TRAP(NdrInterfacePointerFree)
TRAP(NdrInterfacePointerMarshall) TRAP(NdrInterfacePointerMemorySize)
TRAP(NdrInterfacePointerUnmarshall)
