/*
 * PROJECT:     ReactOS API tests
 * LICENSE:     GPL-2.0-or-later (https://spdx.org/licenses/GPL-2.0-or-later)
 * PURPOSE:     FDICopy: folders with different compression types, files that can't be written
 * COPYRIGHT:   Copyright 2026 the VibeOS contributors
 */

#include <stdio.h>
#include <stdlib.h>
#include <windows.h>
#include <fdi.h>
#include <wine/test.h>

#define ok_int(got, want) ok((got) == (want), #got " is %d, not %d\n", (int)(got), (int)(want))

#include "types_cab.h"

static DWORD size;                      /* how much of it can be read */
static LONG positions[8];               /* Windows opens the cabinet more than once */
static int opened;
static void *blocks[256];
static int allocated, wrong_frees;
static char out[4][2048];
static UINT written[4];
static int files;
static int closed, finished;              /* files: by the callback, by the notification */
static int failing;                       /* the file whose writes or notification fail */
static enum { NOTHING, WRITE_ERROR, SHORT_WRITE, NOT_FINISHED, ABORTED } failure;
static ERF erf;

static void *CDECL fdi_alloc(ULONG cb)
{
    void *p = calloc(1, cb);
    int i;

    for (i = 0; i < ARRAYSIZE(blocks); i++)
    {
        if (!blocks[i])
        {
            blocks[i] = p;
            allocated++;
            return p;
        }
    }
    free(p);
    return NULL;
}

static void CDECL fdi_free(void *p)
{
    int i;

    if (!p) return;
    for (i = 0; i < ARRAYSIZE(blocks); i++)
    {
        if (blocks[i] == p)
        {
            blocks[i] = NULL;
            allocated--;
            free(p);
            return;
        }
    }
    wrong_frees++;
}

static INT_PTR CDECL fdi_open(char *name, int oflag, int pmode)
{
    if (opened == ARRAYSIZE(positions)) return -1;
    positions[opened] = 0;
    return 100 + opened++;
}

static UINT CDECL fdi_read(INT_PTR hf, void *pv, UINT cb)
{
    LONG *position = &positions[hf - 100];
    UINT left = (DWORD)*position < size ? size - *position : 0;

    if (cb > left) cb = left;
    memcpy(pv, cabinet + *position, cb);
    *position += cb;
    return cb;
}

static UINT CDECL fdi_write(INT_PTR hf, void *pv, UINT cb)
{
    int i = (int)hf - 1;

    if (hf == failing && (failure == WRITE_ERROR || failure == SHORT_WRITE))
    {
        SetLastError(ERROR_DISK_FULL);
        return failure == WRITE_ERROR ? (UINT)-1 : cb - 1;
    }
    if (i < 0 || i > 3 || written[i] + cb > sizeof(out[i])) return 0;
    memcpy(out[i] + written[i], pv, cb);
    written[i] += cb;
    return cb;
}

static int CDECL fdi_close(INT_PTR hf)
{
    if (hf < 100) closed++;
    return 0;
}

static LONG CDECL fdi_seek(INT_PTR hf, LONG dist, int seektype)
{
    LONG *position = &positions[hf - 100];

    *position = seektype == 0 ? dist : seektype == 1 ? *position + dist : (LONG)size + dist;
    return *position;
}

static INT_PTR CDECL notify(FDINOTIFICATIONTYPE type, FDINOTIFICATION *info)
{
    switch (type)
    {
        case fdintCOPY_FILE: return ++files;
        case fdintCLOSE_FILE_INFO:
            finished++;
            if (info->hf != failing || failure < NOT_FINISHED) return TRUE;
            SetLastError(ERROR_ACCESS_DENIED);
            return failure == ABORTED ? -1 : FALSE;
        case fdintNEXT_CABINET: return -1;
        default: return 0;
    }
}

static BOOL unpack(DWORD bytes)
{
    char name[] = "types.cab", path[] = "";
    HFDI hfdi;
    BOOL ret;

    size = bytes;
    files = allocated = wrong_frees = opened = closed = finished = 0;
    memset(&erf, 0, sizeof(erf));
    memset(written, 0, sizeof(written));
    memset(blocks, 0, sizeof(blocks));
    hfdi = FDICreate(fdi_alloc, fdi_free, fdi_open, fdi_read, fdi_write, fdi_close, fdi_seek, cpuUNKNOWN, &erf);
    ok(hfdi != NULL, "FDICreate failed\n");
    if (!hfdi) return FALSE;
    ret = FDICopy(hfdi, name, path, 0, notify, NULL, NULL);
    FDIDestroy(hfdi);
    return ret;
}

START_TEST(FDICopy)
{
    char one[2048], two[2048];
    int i, n1 = 0, n2 = 0;

    for (i = 0; i < 40; i++)
    {
        n1 += sprintf(one + n1, "line %d of one\r\n", i);
        n2 += sprintf(two + n2, "%d is two\r\n", i * i);
    }

    ok(unpack(sizeof(cabinet)), "FDICopy failed\n");
    ok_int(files, 4);
    for (i = 0; i < 4; i++)
    {
        const char *want = i & 1 ? two : one;
        UINT bytes = i & 1 ? n2 : n1;

        ok(written[i] == bytes, "file %d: %u bytes, not %u\n", i, written[i], bytes);
        ok(!memcmp(out[i], want, bytes), "file %d has other contents\n", i);
    }
    ok_int(wrong_frees, 0);
    ok_int(allocated, 0);

    ok_int(finished, 4);
    ok_int(closed, 0);

    /* the end is missing: the file that isn't complete is closed without the notification */
    ok(!unpack(sizeof(cabinet) - 20), "FDICopy succeeded\n");
    ok_int(files, 4);
    ok_int(finished, 3);
    ok_int(closed, 1);
    ok_int(erf.erfOper, FDIERROR_CORRUPT_CABINET);
    ok_int(wrong_frees, 0);
    ok_int(allocated, 0);

    /* the file table is cut off in the first name */
    ok(!unpack(87), "FDICopy succeeded\n");
    ok_int(files, 0);
    ok_int(wrong_frees, 0);
    ok_int(allocated, 0);

    /* the second file can't be written */
    failing = 2;
    for (failure = WRITE_ERROR; failure <= ABORTED; failure++)
    {
        BOOL by_write = failure <= SHORT_WRITE;

        SetLastError(0xdeadbeef);
        ok(!unpack(sizeof(cabinet)), "%d: FDICopy succeeded\n", failure);
        ok(GetLastError() == (by_write ? ERROR_DISK_FULL : ERROR_ACCESS_DENIED), "%d: error %lu\n", failure, GetLastError());
        ok(erf.fError, "%d: no error\n", failure);
        ok(erf.erfOper == (failure == ABORTED ? FDIERROR_USER_ABORT : FDIERROR_TARGET_FILE), "%d: %d\n", failure, erf.erfOper);
        ok(files == 2, "%d: %d files\n", failure, files);
        ok(finished == (by_write ? 1 : 2), "%d: %d finished\n", failure, finished);
        ok(closed == (by_write ? 1 : 0), "%d: %d closed\n", failure, closed);
        ok_int(wrong_frees, 0);
        ok_int(allocated, 0);
    }
    failure = NOTHING;
}
