/* What the vendored checker uses of the NT headers, for the host. */
#pragma once
#include <assert.h>
#include <limits.h>
#include <stdarg.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/types.h>

typedef uint32_t ULONG; typedef int32_t LONG; typedef int32_t NTSTATUS; typedef uint8_t BOOLEAN;
typedef uint16_t WCHAR, USHORT; typedef void *PVOID, *HANDLE; typedef char CHAR, *PCHAR;
typedef long long LONGLONG; typedef size_t SIZE_T; typedef uint8_t UCHAR; typedef int16_t SHORT;
#define __int64 long long
#define VOID void
typedef union { LONGLONG QuadPart; struct { ULONG LowPart; LONG HighPart; }; } LARGE_INTEGER;
typedef struct { USHORT Length, MaximumLength; WCHAR *Buffer; } UNICODE_STRING, *PUNICODE_STRING;
typedef struct { PUNICODE_STRING ObjectName; } OBJECT_ATTRIBUTES;
typedef struct { NTSTATUS Status; SIZE_T Information; } IO_STATUS_BLOCK;
typedef struct { SHORT Year, Month, Day, Hour, Minute, Second, Milliseconds, Weekday; } TIME_FIELDS;
#define InitializeObjectAttributes(p, n, a, r, s) ((p)->ObjectName = (n))
#define STATUS_SUCCESS 0
#define TRUE 1
#define FALSE 0
#define DBG 1
#define STATUS_IO_DEVICE_ERROR ((NTSTATUS)0xC0000185)
#define NT_SUCCESS(s) ((NTSTATUS)(s) >= 0)
#define DECLSPEC_NORETURN __attribute__((noreturn))
#define __RELFILE__ __FILE__
#define DPRINT1(...) ((void)0)
#define DPRINT(...) ((void)0)
#define FILE_GENERIC_READ 1
#define FILE_GENERIC_WRITE 2
#define FILE_SHARE_READ 1
#define FILE_SHARE_WRITE 2
#define FILE_SYNCHRONOUS_IO_ALERT 0
#define FILE_DEVICE_FILE_SYSTEM 9
#define METHOD_BUFFERED 0
#define FILE_ANY_ACCESS 0
#define CTL_CODE(d, f, m, a) (((d) << 16) | ((a) << 14) | ((f) << 2) | (m))
#define FSCTL_LOCK_VOLUME 0x90018
#define FSCTL_UNLOCK_VOLUME 0x9001c
#define FSCTL_DISMOUNT_VOLUME 0x90020
#define HEAP_ZERO_MEMORY 8
#define NtCurrentProcess() ((HANDLE)-1)
#define RtlGetProcessHeap() ((PVOID)0)

NTSTATUS NtOpenFile(HANDLE *, ULONG, OBJECT_ATTRIBUTES *, IO_STATUS_BLOCK *, ULONG, ULONG);
NTSTATUS NtClose(HANDLE);
NTSTATUS NtReadFile(HANDLE, HANDLE, PVOID, PVOID, IO_STATUS_BLOCK *, PVOID, ULONG, LARGE_INTEGER *, ULONG *);
NTSTATUS NtWriteFile(HANDLE, HANDLE, PVOID, PVOID, IO_STATUS_BLOCK *, PVOID, ULONG, LARGE_INTEGER *, ULONG *);
NTSTATUS NtFlushBuffersFile(HANDLE, IO_STATUS_BLOCK *);
NTSTATUS NtFsControlFile(HANDLE, HANDLE, PVOID, PVOID, IO_STATUS_BLOCK *, ULONG, PVOID, ULONG, PVOID, ULONG);
NTSTATUS NtTerminateProcess(HANDLE, NTSTATUS);
PVOID RtlAllocateHeap(PVOID, ULONG, SIZE_T);
BOOLEAN RtlFreeHeap(PVOID, ULONG, PVOID);
#define _snprintf snprintf
void RtlSecondsSince1970ToTime(ULONG, LARGE_INTEGER *);
void RtlTimeToTimeFields(LARGE_INTEGER *, TIME_FIELDS *);
void VfatPrintV(PCHAR, va_list);
void VfatPrint(PCHAR, ...);
__attribute__((noreturn)) void vfat_give_up(void);

#include "dosfsck.h"
