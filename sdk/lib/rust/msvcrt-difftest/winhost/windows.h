/* Just enough <windows.h> to compile tools/payloads/crtvalue/crtvalue.c on the host
 * (-DHOST), for tests/windows.rs. The standard headers come first: `long` is 32-bit on
 * Windows and becomes `int` below. */
#pragma once
#include <stdarg.h>
#include <stddef.h>
#include <stdint.h>
#ifdef __x86_64__ /* the CRT's va_list is a flat pointer; System V's is not */
#define FLATVA __attribute__((ms_abi))
#undef va_list
#undef va_start
#undef va_end
#define va_list __builtin_ms_va_list
#define va_start __builtin_ms_va_start
#define va_end __builtin_ms_va_end
#else
#define FLATVA
#endif
#define long int
#define __cdecl
#define WINAPI
#define CALLBACK
#define EXCEPTION_CONTINUE_SEARCH 0
#define EXCEPTION_CONTINUE_EXECUTION (-1)
typedef wchar_t WCHAR; /* -fshort-wchar */
typedef int LONG;
typedef unsigned ULONG;
typedef void *HMODULE;
typedef struct { int unused; } CONTEXT;
typedef struct { unsigned ExceptionCode; } EXCEPTION_RECORD;
typedef struct { EXCEPTION_RECORD *ExceptionRecord; CONTEXT *ContextRecord; } EXCEPTION_POINTERS;
#define DbgPrint crtvalue_print
/* tests/windows.rs */
void *host_export(const char *name);
void host_print(const char *text, size_t n);
#define GetProcAddress(h, name) ((void)(h), host_export(name))
#define GetModuleHandleW(name) ((HMODULE)0)
#define LoadLibraryA(name) ((HMODULE)1)
#define AddVectoredExceptionHandler(first, f) ((void)(f))
#define RtlCaptureContext(c) ((void)(c))
