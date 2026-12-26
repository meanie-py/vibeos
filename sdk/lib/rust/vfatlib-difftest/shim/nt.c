/* ntdll and the FAT driver, as far as the checker calls them, on an image file. */
#include "vfatlib.h"
#undef printf
#undef free
#undef calloc
#include <unistd.h>
#include <fcntl.h>
#include <setjmp.h>

static jmp_buf guard;
void vfat_give_up(void) { longjmp(guard, 1); }
NTSTATUS shim_guard(void (*body)(void *), void *context)
{
    if (setjmp(guard)) return 0xC0000001;
    body(context);
    return 0;
}

int shim_refuse_lock;
static int reads;
int shim_fail_read; /* the n-th read and all after it fail, from 1 */
int shim_fail_write; /* the n-th write fails, from 1 */
int shim_drop_write; /* the n-th write and all after it succeed, and change nothing */
int shim_system; /* the system volume: no lock, but its writes can be stopped; 2: nor that */
static int locked, dismounted;

/* Every write that reaches the disk with its data, and every flush (no data), in order. */
static void record(long long at, const void *data, unsigned size)
{
    static FILE *file;
    const char *name = getenv("VFCHK_RECORD");
    if (!name || (!file && !(file = fopen(name, "wb")))) return;
    fwrite(&at, 8, 1, file); fwrite(&size, 4, 1, file); fwrite(data, 1, size, file); fflush(file);
}

void shim_print(const char *text) { fputs(text, stdout); fflush(stdout); }
void VfatPrintV(PCHAR format, va_list args) { vfprintf(stdout, format, args); fflush(stdout); }
void VfatPrint(PCHAR format, ...)
{
    va_list args; va_start(args, format);
    if (strstr(format, "%S")) printf("Chkdsk complete\n"); else VfatPrintV(format, args);
    va_end(args);
}
NTSTATUS NtOpenFile(HANDLE *h, ULONG access, OBJECT_ATTRIBUTES *o, IO_STATUS_BLOCK *i, ULONG s, ULONG p)
{
    int fd = open(getenv("VFCHK_IMAGE"), access & FILE_GENERIC_WRITE ? O_RDWR : O_RDONLY);
    if (fd < 0) return 0xC0000034;
    *h = (HANDLE)(intptr_t)fd; printf("NT: open %s\n", access & FILE_GENERIC_WRITE ? "rw" : "ro");
    return 0;
}
NTSTATUS NtClose(HANDLE h) { printf("NT: close after %d reads\n", reads); return close((int)(intptr_t)h) ? 0xC0000008 : 0; }
NTSTATUS NtReadFile(HANDLE h, HANDLE e, PVOID a, PVOID c, IO_STATUS_BLOCK *i, PVOID b, ULONG n, LARGE_INTEGER *o, ULONG *k)
{
    if (++reads >= shim_fail_read && shim_fail_read) { printf("NT: unreadable\n"); return 0xC000009C; }
    ssize_t got = pread((int)(intptr_t)h, b, n, o->QuadPart);
    return got == (ssize_t)n ? 0 : 0xC0000011;
}
NTSTATUS NtWriteFile(HANDLE h, HANDLE e, PVOID a, PVOID c, IO_STATUS_BLOCK *i, PVOID b, ULONG n, LARGE_INTEGER *o, ULONG *k)
{
    static int writes;
    printf("NT: write %s%s\n", locked == 2 ? "stopped" : locked && !dismounted ? "locked" : "UNLOCKED", o->QuadPart ? "" : " boot");
    /* the disk is gone: this write and all after it */
    if (++writes >= shim_fail_write && shim_fail_write) return 0xC0000185;
    if (writes >= shim_drop_write && shim_drop_write) return 0;
    record(o->QuadPart, b, n);
    return pwrite((int)(intptr_t)h, b, n, o->QuadPart) == (ssize_t)n ? 0 : 0xC0000022;
}
NTSTATUS NtFsControlFile(HANDLE h, HANDLE e, PVOID a, PVOID c, IO_STATUS_BLOCK *i, ULONG code, PVOID in, ULONG il, PVOID out, ULONG ol)
{
    unsigned char boot[512];
    switch (code) {
    case FSCTL_LOCK_VOLUME: printf("NT: lock\n"); if (shim_refuse_lock || shim_system) return 0xC0000022; locked = 1; return 0;
    case FSCTL_UNLOCK_VOLUME: printf("NT: unlock\n"); locked = 0; return 0;
    case FSCTL_DISMOUNT_VOLUME: printf("NT: dismount\n"); dismounted = 1; return 0;
    case FSCTL_STOP_WRITES: {
        const char *late = getenv("VFCHK_LATE");
        printf("NT: %s writes\n", *(char *)in ? "stop" : "allow");
        if (shim_system != 1) return 0xC0000184;
        locked = *(char *)in ? 2 : 0;
        if (locked && late) { /* what the driver still had to write */
            char b[4096]; ssize_t n; off_t o = 0; int f = open(late, O_RDONLY);
            for (; (n = read(f, b, sizeof b)) > 0; o += n) pwrite((int)(intptr_t)h, b, n, o);
            close(f);
        }
        return 0;
    }
    default: /* is the volume dirty? as fastfat's FatCheckDirtyBit */
        if (pread((int)(intptr_t)h, boot, 512, 0) != 512) return 0xC0000185;
        *(ULONG *)out = boot[boot[22] | boot[23] ? 0x25 : 0x41] & 1;
        return 0;
    }
}
NTSTATUS NtTerminateProcess(HANDLE h, NTSTATUS code) { printf("NT: terminate %d\n", code); fflush(stdout); _exit(77); }
PVOID RtlAllocateHeap(PVOID h, ULONG f, SIZE_T n) { return f & HEAP_ZERO_MEMORY ? calloc(1, n) : malloc(n); }
BOOLEAN RtlFreeHeap(PVOID h, ULONG f, PVOID p) { free(p); return 1; }
void RtlTimeToTimeFields(LARGE_INTEGER *t, TIME_FIELDS *f) { memset(f, 0, sizeof *f); f->Year = 2026; f->Month = f->Day = 1; }
void RtlSecondsSince1970ToTime(ULONG s, LARGE_INTEGER *t) { t->QuadPart = s; }
NTSTATUS NtFlushBuffersFile(HANDLE h, IO_STATUS_BLOCK *i) { printf("NT: flush\n"); record(0, "", 0); return 0; }
