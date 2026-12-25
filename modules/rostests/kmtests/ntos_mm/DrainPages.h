/*
 * PROJECT:     ReactOS kernel-mode tests
 * LICENSE:     LGPL-2.1-or-later (https://spdx.org/licenses/LGPL-2.1-or-later)
 * PURPOSE:     Taking every free page, for the tests of what the kernel does without one
 */

#pragma once

#define OOM_MAX_MDLS 8192
static PMDL OomMdls[OOM_MAX_MDLS];

/* Take every page the allocator will give, big chunks first; returns the new MDL count */
static
ULONG
DrainPages(
    _In_ ULONG Count)
{
    static const SIZE_T ChunkSizes[] = { 32 * 1024 * 1024, 64 * 1024, PAGE_SIZE };
    PHYSICAL_ADDRESS LowAddress, HighAddress, SkipBytes;
    ULONG c;

    LowAddress.QuadPart = 0;
    HighAddress.QuadPart = -1;
    SkipBytes.QuadPart = 0;
    for (c = 0; c < RTL_NUMBER_OF(ChunkSizes); c++)
    {
        while (Count < OOM_MAX_MDLS)
        {
            OomMdls[Count] = MmAllocatePagesForMdl(LowAddress, HighAddress, SkipBytes, ChunkSizes[c]);
            if (OomMdls[Count] == NULL)
                break;
            Count++;
        }
    }
    return Count;
}

static
VOID
GiveBackPages(
    _In_ ULONG First,
    _In_ ULONG Count)
{
    ULONG i;

    for (i = First; i < Count; i++)
    {
        MmFreePagesFromMdl(OomMdls[i]);
        ExFreePoolWithTag(OomMdls[i], 0);
        OomMdls[i] = NULL;
    }
}

/* DrainPages this often, with a pause after each, leaves the balancer nothing to give */
#define OOM_DRAIN_ROUNDS 8
