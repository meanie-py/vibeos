/*
 * PROJECT:     ReactOS kernel-mode tests
 * LICENSE:     LGPL-2.1+ (https://spdx.org/licenses/LGPL-2.1+)
 * PURPOSE:     Control codes of the test for the TEB pointer of an exiting thread
 */

#pragma once

#define IOCTL_WATCH_PROCESS 1 /* ULONG: the ID of the process whose exit is watched */
#define IOCTL_CHECK_EXIT    2 /* that process has exited: report what was seen */
