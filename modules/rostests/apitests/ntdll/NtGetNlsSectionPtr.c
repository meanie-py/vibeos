/*
 * PROJECT:     ReactOS API tests
 * LICENSE:     LGPL-2.1-or-later (https://spdx.org/licenses/LGPL-2.1-or-later)
 * PURPOSE:     Output sizes and bad pointers of NtGetNlsSectionPtr and NtInitializeNlsFiles
 *
 * Built 32-bit and run under WoW64, the guards catch a thunk that stores a 64-bit pointer or
 * size into a 32-bit variable. Wine's kernel32:locale test covers the data itself.
 */

#include "precomp.h"

#define GUARD 0xA5A5A5A5

NTSYSAPI NTSTATUS NTAPI NtGetNlsSectionPtr(ULONG, ULONG, PVOID, PVOID *, SIZE_T *);
NTSYSAPI NTSTATUS NTAPI NtInitializeNlsFiles(PVOID *, LCID *, LARGE_INTEGER *);

typedef struct { PVOID Value; ULONG Guard[2]; } GUARDED_POINTER;
typedef struct { SIZE_T Value; ULONG Guard[2]; } GUARDED_SIZE;
typedef struct { LCID Value; ULONG Guard[2]; } GUARDED_LCID;
typedef struct { LARGE_INTEGER Value; ULONG Guard[2]; } GUARDED_LARGE;

#define ok_guard(g) ok((g).Guard[0] == GUARD && (g).Guard[1] == GUARD, \
    #g ": wrote past the value: %08lx %08lx\n", (g).Guard[0], (g).Guard[1])

START_TEST(NtGetNlsSectionPtr)
{
    GUARDED_POINTER Base;
    GUARDED_SIZE Size;
    GUARDED_LCID Locale;
    GUARDED_LARGE Offset;
    PVOID Bad[3];
    NTSTATUS Status;
    ULONG i;

    memset(&Base, 0xA5, sizeof(Base));
    memset(&Size, 0xA5, sizeof(Size));
    Status = NtGetNlsSectionPtr(11, 437, NULL, &Base.Value, &Size.Value);
    ok_hex(Status, STATUS_SUCCESS);
    ok_guard(Base);
    ok_guard(Size);
    if (NT_SUCCESS(Status))
    {
        /* A code page file starts with its header size in words, then the code page */
        ok(((PUSHORT)Base.Value)[1] == 437, "code page %u\n", ((PUSHORT)Base.Value)[1]);
        ok(Size.Value > 0x10000 && Size.Value <= 0x20000, "size %Iu\n", Size.Value);
        ok_hex(NtUnmapViewOfSection(NtCurrentProcess(), Base.Value), STATUS_SUCCESS);
    }

    memset(&Base, 0xA5, sizeof(Base));
    memset(&Locale, 0xA5, sizeof(Locale));
    memset(&Offset, 0xA5, sizeof(Offset));
    Status = NtInitializeNlsFiles(&Base.Value, &Locale.Value, &Offset.Value);
    ok_hex(Status, STATUS_SUCCESS);
    ok_guard(Base);
    ok_guard(Locale);
    ok_guard(Offset);
    if (NT_SUCCESS(Status))
    {
        ok(((PULONG)Base.Value)[4] != 0, "no locale table\n");
        ok_hex(NtUnmapViewOfSection(NtCurrentProcess(), Base.Value), STATUS_SUCCESS);
    }

    /* A pointer that cannot be written is an error, not a fault, whichever argument it is */
    Bad[0] = NULL;
    Bad[1] = (PVOID)((ULONG_PTR)-16);
    Bad[2] = VirtualAlloc(NULL, 0x1000, MEM_COMMIT | MEM_RESERVE, PAGE_READONLY);
    ok(Bad[2] != NULL, "VirtualAlloc failed\n");
    for (i = 0; i < RTL_NUMBER_OF(Bad); i++)
    {
        trace("bad pointer %p\n", Bad[i]);
        StartSeh() Status = NtGetNlsSectionPtr(11, 437, NULL, Bad[i], &Size.Value); EndSeh(STATUS_SUCCESS);
        ok_hex(Status, STATUS_ACCESS_VIOLATION);
        StartSeh() Status = NtGetNlsSectionPtr(11, 437, NULL, &Base.Value, Bad[i]); EndSeh(STATUS_SUCCESS);
        ok_hex(Status, STATUS_ACCESS_VIOLATION);
        StartSeh() Status = NtInitializeNlsFiles(Bad[i], &Locale.Value, &Offset.Value); EndSeh(STATUS_SUCCESS);
        ok_hex(Status, STATUS_ACCESS_VIOLATION);
        StartSeh() Status = NtInitializeNlsFiles(&Base.Value, Bad[i], &Offset.Value); EndSeh(STATUS_SUCCESS);
        ok_hex(Status, STATUS_ACCESS_VIOLATION);
        StartSeh() Status = NtInitializeNlsFiles(&Base.Value, &Locale.Value, Bad[i]); EndSeh(STATUS_SUCCESS);
        ok_hex(Status, STATUS_ACCESS_VIOLATION);
    }
    VirtualFree(Bad[2], 0, MEM_RELEASE);
}
