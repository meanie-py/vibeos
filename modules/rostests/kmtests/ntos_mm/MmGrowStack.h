/*
 * PROJECT:     ReactOS kernel-mode tests
 * LICENSE:     LGPL-2.1+ (https://spdx.org/licenses/LGPL-2.1+)
 * PURPOSE:     Shared by both parts of the test for a kernel stack that cannot grow
 */

#pragma once

#define IOCTL_CALL_BACK 1 /* CALL_BACK_RESULT */

typedef struct _CALL_BACK_RESULT
{
    BOOLEAN IsWindowThread;
    ULONG PagesCame; /* tries in which somebody freed a page, so that the stack could grow */
    NTSTATUS StatusWithoutPages;
    NTSTATUS StatusWithPages;
    ULONG64 LimitBefore;
    ULONG64 LimitWithoutPages;
    ULONG64 LimitWithPages;
} CALL_BACK_RESULT, *PCALL_BACK_RESULT;
