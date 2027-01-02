/*
 * PROJECT:     ReactOS API tests
 * LICENSE:     LGPL-2.1-or-later (https://spdx.org/licenses/LGPL-2.1-or-later)
 * PURPOSE:     Characters whose CT_CTYPE1 type on Windows is not what Unicode's category gives, and
 *              CT_CTYPE3's bit for combining marks
 *
 * The expected values were measured on Windows 11 (26300).
 */

#include "precomp.h"

START_TEST(GetStringTypeW)
{
    static const struct { WCHAR First, Last; WORD Type; } Tests[] =
    {
        { 'A', 'F', C1_DEFINED | C1_ALPHA | C1_UPPER | C1_XDIGIT },
        { 0x00AA, 0x00AA, C1_DEFINED | C1_ALPHA | C1_LOWER | C1_PUNCT },
        { 0x02B9, 0x02BA, C1_DEFINED },             /* modifier letters */
        { 0x02C6, 0x02CF, C1_DEFINED },
        { 0x0E31, 0x0E31, C1_DEFINED | C1_ALPHA },  /* Thai vowel sign */
        { 0x0F14, 0x0F14, C1_DEFINED },
        { 0x17B4, 0x17B5, C1_DEFINED | C1_CNTRL },
        { 0x180E, 0x180E, C1_DEFINED | C1_SPACE },
        { 0x19B0, 0x19C0, C1_DEFINED },             /* New Tai Lue vowels */
        { 0x19DE, 0x19DF, C1_DEFINED | C1_PUNCT },
        { 0x1D62, 0x1D6A, C1_DEFINED | C1_ALPHA | C1_LOWER },
        { 0x2308, 0x230B, C1_DEFINED },             /* ceiling and floor */
        { 0xA717, 0xA71F, C1_DEFINED },
    };
    static const struct { WCHAR First, Last; BOOL Nonspacing; } Marks[] =
    {
        { 'A', 'Z', FALSE }, { 0x0300, 0x036F, TRUE }, { 0x0391, 0x03A1, FALSE }, { 0x0483, 0x0487, TRUE },
        { 0x0591, 0x05BD, TRUE }, { 0x05D0, 0x05EA, FALSE }, { 0x064B, 0x0652, TRUE }, { 0x0E34, 0x0E3A, TRUE },
        { 0x20D0, 0x20DC, TRUE }, { 0x3041, 0x3096, FALSE }, { 0x3099, 0x309A, TRUE }, { 0xFE20, 0xFE23, TRUE },
    };
    WORD Type;
    ULONG i;
    WCHAR c;

    for (i = 0; i < RTL_NUMBER_OF(Tests); i++)
    {
        for (c = Tests[i].First; c <= Tests[i].Last; c++)
        {
            Type = 0xDEAD;
            ok(GetStringTypeW(CT_CTYPE1, &c, 1, &Type), "%04x: error %lu\n", c, GetLastError());
            ok(Type == Tests[i].Type, "%04x: type %03x, expected %03x\n", c, Type, Tests[i].Type);
        }
    }

    for (i = 0; i < RTL_NUMBER_OF(Marks); i++)
    {
        for (c = Marks[i].First; c <= Marks[i].Last; c++)
        {
            Type = 0xDEAD;
            ok(GetStringTypeW(CT_CTYPE3, &c, 1, &Type), "%04x: error %lu\n", c, GetLastError());
            ok(!!(Type & C3_NONSPACING) == Marks[i].Nonspacing, "%04x: type 3 %04x\n", c, Type);
        }
    }
}
