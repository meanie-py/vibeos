/*
 * PROJECT:     ReactOS API tests
 * LICENSE:     GPL-2.0-or-later (https://spdx.org/licenses/GPL-2.0-or-later)
 * PURPOSE:     snprintf for programs that have to start on Windows, whose msvcrt.dll lacks it
 */

#include <stdarg.h>
#include <stddef.h>

int __cdecl _vscprintf(const char *Format, va_list Arguments);
int __cdecl _vsnprintf(char *Buffer, size_t Size, const char *Format, va_list Arguments);

/* As in C99: always terminated, and the result is the length of the whole text. */
int __cdecl snprintf(char *Buffer, size_t Size, const char *Format, ...)
{
    va_list Arguments;
    int Length;

    va_start(Arguments, Format);
    Length = _vscprintf(Format, Arguments);
    va_end(Arguments);
    if (Size == 0)
        return Length;

    va_start(Arguments, Format);
    _vsnprintf(Buffer, Size, Format, Arguments);
    va_end(Arguments);
    Buffer[Size - 1] = 0;
    return Length;
}

/* What code compiled for a DLL's snprintf calls through. */
#ifdef _M_IX86
extern void *const ImportedSnprintf __asm__("__imp__snprintf");
#else
extern void *const ImportedSnprintf __asm__("__imp_snprintf");
#endif
void *const ImportedSnprintf = (void *)snprintf;
