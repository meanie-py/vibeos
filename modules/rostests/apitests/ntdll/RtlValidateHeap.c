/*
 * PROJECT:     ReactOS API tests
 * LICENSE:     GPL-2.0-or-later (https://spdx.org/licenses/GPL-2.0-or-later)
 * PURPOSE:     A heap is valid after a large block was freed, wherever in a page it begins
 */

#include "precomp.h"

START_TEST(RtlValidateHeap)
{
    /* The heap's unit; block sizes are multiples of it. */
    const SIZE_T Unit = 2 * sizeof(PVOID);
    PVOID Heap, Before, Large, After, Again;
    SIZE_T Offset;
    ULONG Bad = 0;

    for (Offset = 0; Offset < 0x1000; Offset += Unit)
    {
        Heap = RtlCreateHeap(HEAP_GROWABLE, NULL, 0x100000, 0x1000, NULL, NULL);
        if (!Heap)
        {
            skip("no heap\n");
            return;
        }

        /* The first block decides where in its page the large one begins. The last one keeps it
         * from being the end of the heap. */
        Before = RtlAllocateHeap(Heap, 0, 0x1000 + Offset);
        Large = RtlAllocateHeap(Heap, 0, 0x20000);
        After = RtlAllocateHeap(Heap, 0, 0x100);
        ok(Before && Large && After, "0x%Ix: a block is missing\n", Offset);
        ok(RtlValidateHeap(Heap, 0, NULL), "0x%Ix: not valid before\n", Offset);

        /* Large enough for its pages to be given back. */
        ok(RtlFreeHeap(Heap, 0, Large), "0x%Ix: not freed\n", Offset);
        if (!RtlValidateHeap(Heap, 0, NULL))
        {
            Bad++;
            trace("0x%Ix: not valid after the block at %p was freed\n", Offset, Large);
        }

        /* The place can be used again. */
        Again = RtlAllocateHeap(Heap, HEAP_ZERO_MEMORY, 0x18000);
        ok(Again != NULL, "0x%Ix: no block in the freed place\n", Offset);
        if (Again)
            memset(Again, 0xCC, 0x18000);
        if (!RtlValidateHeap(Heap, 0, NULL))
        {
            Bad++;
            trace("0x%Ix: not valid after the place was used again\n", Offset);
        }
        RtlDestroyHeap(Heap);
    }
    ok(Bad == 0, "%lu times a heap was not valid\n", Bad);
}
