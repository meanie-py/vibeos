/*
 * FILE:            win32ss/napi.h
 * COPYRIGHT:       GNU GPL, see COPYING in the top level directory
 * PURPOSE:         System Call Table for Native API
 * PROGRAMMER:      Timo Kreuzer
 */

#include "w32ksvcfail.h"

#define SVC_(name, argcount) argcount * sizeof(void *),
UCHAR Win32kSSPT[] = {
#ifdef _WIN64
#include "w32ksvc64.h"
#else
#include "w32ksvc32.h"
#endif
};
#undef SVC_

/* The service table, then one signed byte per service: what the call returns when the
 * thread's GUI conversion fails (see w32ksvcfail.h). NT keeps those bytes directly after
 * the table, at Base + Limit entries, and the kernel's failed-conversion path reads them
 * from there; one struct makes them contiguous by construction, not by link order.
 * Win32kSSDT names the table (the struct's first member) for KeAddSystemServiceTable. */
struct W32K_SERVICE_TABLE
{
    ULONG_PTR Base[sizeof(Win32kSSPT)];
    SCHAR FailureValue[sizeof(Win32kSSPT)];
};

#define SVC_(name, argcount) (ULONG_PTR)Nt##name,
#define FAIL_(name, argcount) W32KFAIL_##name,
struct W32K_SERVICE_TABLE Win32kServiceTable = {
    {
#ifdef _WIN64
#include "w32ksvc64.h"
#else
#include "w32ksvc32.h"
#endif
    },
#undef SVC_
#define SVC_ FAIL_
    {
#ifdef _WIN64
#include "w32ksvc64.h"
#else
#include "w32ksvc32.h"
#endif
    },
};
#undef SVC_
#undef FAIL_
#define Win32kSSDT (Win32kServiceTable.Base)

#define MIN_SYSCALL_NUMBER    0x1000
#define NUMBER_OF_SYSCALLS    (sizeof(Win32kSSPT) / sizeof(Win32kSSPT[0]))
#define MAX_SYSCALL_NUMBER    0x1000 + (NUMBER_OF_SYSCALLS - 1)
ULONG Win32kNumberOfSysCalls = NUMBER_OF_SYSCALLS;
