/* modrun probe: the fields of a fiber, read where Windows 11 has them. Some programs read a fiber
 * directly. The offsets are written out here, so that this test doesn't depend on any header. */
#include <windows.h>
#include <stdio.h>

#ifdef _WIN64
#define TEB_ACTIVATION 0x2C8
#define TEB_FLS 0x17C8
#define FIBER_CONTEXT 0x30
#else
#define TEB_ACTIVATION 0x1A8
#define TEB_FLS 0xFB4
#define FIBER_CONTEXT 0x14
#endif
/* Behind the context: Wx86Tib, the activation context stack, the FLS data */
#define FIBER_ACTIVATION (FIBER_CONTEXT + sizeof(CONTEXT) + sizeof(void *))
#define FIBER_FLS (FIBER_ACTIVATION + sizeof(void *))
#define AT(p, off, type) (*(type *)((BYTE *)(p) + (off)))

static void *first, *second;
static void *activation, *fls_data;
static DWORD slot;

static void check(const char *who, void *fiber, void *data, void *stack_base, void *act, void *fls)
{
    printf("%s: data=%d stack=%d activation=%d fls=%d\n", who, AT(fiber, 0, void *) == data,
           AT(fiber, 2 * sizeof(void *), void *) == stack_base,
           AT(fiber, FIBER_ACTIVATION, void *) == act, AT(fiber, FIBER_FLS, void *) == fls);
}

static void *first_base;

static void WINAPI other(void *arg)
{
    BYTE *teb = (BYTE *)NtCurrentTeb();

    check("suspended", first, (void *)0x1234, first_base, activation, fls_data);
    printf("own: activation=%d fls=%d\n", AT(teb, TEB_ACTIVATION, void *) != activation,
           FlsGetValue(slot) == NULL);
    FlsSetValue(slot, (void *)0x22);
    second = arg;
    SwitchToFiber(first);
    printf("again: fls=%d\n", FlsGetValue(slot) == (void *)0x22);
    SwitchToFiber(first);
}

int main(void)
{
    BYTE *teb = (BYTE *)NtCurrentTeb();
    void *fiber;

    setvbuf(stdout, NULL, _IONBF, 0);
    slot = FlsAlloc(NULL);
    FlsSetValue(slot, (void *)0x11);
    first = ConvertThreadToFiberEx((void *)0x1234, FIBER_FLAG_FLOAT_SWITCH);
    first_base = AT(teb, sizeof(void *), void *);
    activation = AT(teb, TEB_ACTIVATION, void *);
    fls_data = AT(teb, TEB_FLS, void *);
    printf("fiber: made=%d activation=%d fls=%d\n", first != NULL, activation != NULL, fls_data != NULL);
    fiber = CreateFiberEx(0, 0, FIBER_FLAG_FLOAT_SWITCH, other, (void *)0x5678);
    SwitchToFiber(fiber);
    printf("back: argument=%d fls=%d activation=%d\n", second == (void *)0x5678,
           FlsGetValue(slot) == (void *)0x11, AT(teb, TEB_ACTIVATION, void *) == activation);
    SwitchToFiber(fiber);
    DeleteFiber(fiber);
    printf("probe done\n");
    return 0;
}
