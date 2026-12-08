/*
 * COPYRIGHT:   See COPYING in the top level directory
 * PROJECT:     ReactOS kernel
 * FILE:        include/reactos/version.h.cmake
 * PURPOSE:     Defines the current version
 * PROGRAMMER:  David Welch (welch@mcmail.com)
 * REVISIONS:
 *  1999-11-06 (ea)
 *      Moved from include/internal in include/reactos
 *      to be used by buildno.
 *  2002-01-17 (ea)
 *      KERNEL_VERSION removed. Use
 *      reactos/buildno.h:KERNEL_VERSION_STR instead.
 */

#ifndef __VERSION_H
#define __VERSION_H

#define KERNEL_VERSION_MAJOR        @KERNEL_VERSION_MAJOR@
#define KERNEL_VERSION_MINOR        @KERNEL_VERSION_MINOR@
#define KERNEL_VERSION_PATCH_LEVEL  @KERNEL_VERSION_PATCH_LEVEL@

#define COPYRIGHT_YEAR "@COPYRIGHT_YEAR@"

/* The Windows version the OS reports (see version.cmake); kernel32.rc's file version. */
#define VIBEOS_NT_VERSION_MAJOR     @VIBEOS_NT_VERSION_MAJOR@
#define VIBEOS_NT_VERSION_MINOR     @VIBEOS_NT_VERSION_MINOR@
#define VIBEOS_NT_VERSION_BUILD     @VIBEOS_NT_VERSION_BUILD@
#define VIBEOS_NT_VERSION_RC        "@VIBEOS_NT_VERSION_MAJOR@.@VIBEOS_NT_VERSION_MINOR@.@VIBEOS_NT_VERSION_BUILD@.0\0"

#endif

/* EOF */
