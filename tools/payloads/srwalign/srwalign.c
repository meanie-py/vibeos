/*
 * srwalign: a thread that has to wait for a slim reader/writer lock is woken, wherever its stack
 * stands. The lock word keeps four state bits in the low bits of the waiter's stack address, so
 * ntdll has to put the wait block on a multiple of 16 itself: 32-bit code calls it with the
 * stack at any multiple of 4. rtl-sync-difftest stresses the lock on the host; this one runs the
 * ntdll_vista of the media.
 */
#include <windows.h>
#include <stdlib.h>

NTSYSAPI ULONG __cdecl DbgPrint(const char *, ...);

#define WAIT_MS 10000

typedef VOID (WINAPI *LOCKFN)(PSRWLOCK);

struct round {
    SRWLOCK lock;
    HANDLE held;
    BOOL ownershared, waitshared;
    unsigned offset;
    volatile LONG contended;
};

/* Call fn(lock) with the stack `offset` bytes below a multiple of 16. */
static void call_at(LOCKFN fn, PSRWLOCK lock, unsigned offset)
{
#ifdef __i386__
    __asm__ volatile("movl %%esp, %%ebx\n\t"
                     "andl $-16, %%esp\n\t"
                     "subl %%ecx, %%esp\n\t"
                     "pushl %%edx\n\t"
                     "call *%%eax\n\t"
                     "movl %%ebx, %%esp"
                     : "+a"(fn), "+c"(offset), "+d"(lock)
                     :
                     : "ebx", "memory", "cc");
#else
    (void)offset; /* the ABI fixes the stack's alignment */
    fn(lock);
#endif
}

static DWORD WINAPI owner(void *arg)
{
    struct round *r = arg;
    DWORD start;

    if (r->ownershared)
        AcquireSRWLockShared(&r->lock);
    else
        AcquireSRWLockExclusive(&r->lock);
    SetEvent(r->held);
    start = GetTickCount();
    while (!(*(volatile ULONG_PTR *)&r->lock & 2) && GetTickCount() - start < WAIT_MS)
        Sleep(1);
    r->contended = (*(volatile ULONG_PTR *)&r->lock & 2) != 0;
    if (r->ownershared)
        ReleaseSRWLockShared(&r->lock);
    else
        ReleaseSRWLockExclusive(&r->lock);
    return 0;
}

static DWORD WINAPI waiter(void *arg)
{
    struct round *r = arg;

    WaitForSingleObject(r->held, INFINITE);
    call_at(r->waitshared ? AcquireSRWLockShared : AcquireSRWLockExclusive, &r->lock, r->offset);
    if (r->waitshared)
        ReleaseSRWLockShared(&r->lock);
    else
        ReleaseSRWLockExclusive(&r->lock);
    return 0;
}

int main(void)
{
    /* owner, waiter; a shared waiter does not wait for a shared owner */
    static const BOOL kinds[3][2] = { { FALSE, FALSE }, { FALSE, TRUE }, { TRUE, FALSE } };
    int kind, rounds = 0, stuck = 0, idle = 0, ok;
    unsigned offset;

    DbgPrint("[SRWALIGN] start bits=%d\n", (int)sizeof(void *) * 8);
    for (kind = 0; kind < 3; kind++) {
        for (offset = 0; offset < 16; offset += 4) {
            struct round *r = calloc(1, sizeof(*r)); /* a stuck round's threads keep it */
            HANDLE t[2];

            r->ownershared = kinds[kind][0];
            r->waitshared = kinds[kind][1];
            r->offset = offset;
            r->held = CreateEventW(NULL, TRUE, FALSE, NULL);
            t[0] = CreateThread(NULL, 0, owner, r, 0, NULL);
            t[1] = CreateThread(NULL, 0, waiter, r, 0, NULL);
            rounds++;
            if (WaitForMultipleObjects(2, t, TRUE, 3 * WAIT_MS) == WAIT_TIMEOUT) {
                stuck++;
                DbgPrint("[SRWALIGN] stuck: owner %s, waiter %s, stack offset %u, word %p\n",
                         r->ownershared ? "shared" : "exclusive",
                         r->waitshared ? "shared" : "exclusive", offset,
                         *(void *volatile *)&r->lock);
            } else if (!r->contended) {
                idle++; /* the waiter never waited, so this round shows nothing */
            }
        }
    }
    ok = !stuck && !idle;
    DbgPrint("[SRWALIGN] done %s bits=%d rounds=%d stuck=%d idle=%d\n", ok ? "PASS" : "FAIL",
             (int)sizeof(void *) * 8, rounds, stuck, idle);
    ExitProcess(!ok);
}
