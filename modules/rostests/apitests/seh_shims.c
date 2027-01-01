/*
 * PROJECT:     ReactOS API tests
 * LICENSE:     GPL-2.0-or-later (https://spdx.org/licenses/GPL-2.0-or-later)
 * PURPOSE:     Bodies for inline SDK functions that a __try block calls
 *
 * clang never inlines a call inside a __try block, and the SDK's __forceinline functions have
 * no body of their own to call. The same as kmtests/kmt_native_seh_shims.c, for user mode.
 * This file includes no SDK header: it would define the function twice. Weak, so that a
 * source that does emit a body wins.
 */

#if defined(__x86_64__)
__attribute__((weak)) void *NtCurrentTeb(void)
{
    void *Teb;
    __asm__("movq %%gs:0x30, %0" : "=r"(Teb));
    return Teb;
}
#elif defined(__aarch64__)
__attribute__((weak)) void *NtCurrentTeb(void)
{
    void *Teb;
    __asm__("mov %0, x18" : "=r"(Teb));
    return Teb;
}
#elif defined(__i386__)
__attribute__((weak)) void *NtCurrentTeb(void)
{
    void *Teb;
    __asm__("movl %%fs:0x18, %0" : "=r"(Teb));
    return Teb;
}
#endif
