/*
 * PROJECT:     ReactOS kernel-mode tests
 * LICENSE:     GPL-2.0-or-later (https://spdx.org/licenses/GPL-2.0-or-later)
 * PURPOSE:     Bitmaps whose stated size and memory differ: only the words of the bits asked for count
 */

#include <kmt_test.h>

START_TEST(RtlBitmap)
{
    RTL_BITMAP Bitmap;
    PULONG Buffer;
    ULONG i;

    /* Two words, and an unmapped page right behind them */
    Buffer = KmtAllocateGuarded(2 * sizeof(ULONG));
    if (skip(Buffer != NULL, "No memory\n"))
        return;

    /* More bits than there is memory for */
    Buffer[0] = Buffer[1] = 0;
    RtlInitializeBitMap(&Bitmap, Buffer, 4096);
    KmtStartSeh()
        RtlSetBits(&Bitmap, 30, 34);
        ok_eq_hex(Buffer[0], 0xc0000000);
        ok_eq_hex(Buffer[1], 0xffffffff);
        RtlClearBits(&Bitmap, 31, 2);
        ok_eq_hex(Buffer[0], 0x40000000);
        ok_eq_hex(Buffer[1], 0xfffffffe);
        RtlSetBit(&Bitmap, 32);
        RtlClearBit(&Bitmap, 63);
        ok_eq_hex(Buffer[1], 0x7fffffff);
        ok(RtlTestBit(&Bitmap, 62) != FALSE, "Bit 62 is clear\n");
        ok(RtlTestBit(&Bitmap, 63) == FALSE, "Bit 63 is set\n");
        ok(RtlAreBitsSet(&Bitmap, 32, 31) != FALSE, "Bits 32 to 62 aren't all set\n");
    KmtEndSeh(STATUS_SUCCESS);

    /* Fewer bits than there is memory for */
    Buffer[0] = Buffer[1] = 0;
    RtlInitializeBitMap(&Bitmap, Buffer, 8);
    KmtStartSeh()
        RtlSetBits(&Bitmap, 40, 3);
        ok_eq_hex(Buffer[1], 0x700);
        RtlClearBits(&Bitmap, 41, 1);
        ok_eq_hex(Buffer[1], 0x500);
        ok(RtlTestBit(&Bitmap, 40) != FALSE, "Bit 40 is clear\n");
    KmtEndSeh(STATUS_SUCCESS);

    /* No bits: nothing is touched, wherever they would start */
    KmtStartSeh()
        RtlSetBits(&Bitmap, 4096, 0);
        RtlClearBits(&Bitmap, 4096, 0);
    KmtEndSeh(STATUS_SUCCESS);

    /* A range whose end overflows is no range */
    for (i = 0; i < 2; i++)
        Buffer[i] = 0;
    RtlInitializeBitMap(&Bitmap, Buffer, 64);
    ok(RtlAreBitsClear(&Bitmap, 5, MAXULONG) == FALSE, "An overflowing range is clear\n");
    ok(RtlAreBitsSet(&Bitmap, 5, MAXULONG) == FALSE, "An overflowing range is set\n");
    ok(RtlAreBitsClear(&Bitmap, 0, 64) != FALSE, "The bitmap isn't clear\n");

    KmtFreeGuarded(Buffer);
}
