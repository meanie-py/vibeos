/*
 * PROJECT:     ReactOS API tests
 * LICENSE:     LGPL-2.1-or-later (https://spdx.org/licenses/LGPL-2.1-or-later)
 * PURPOSE:     Characters whose CT_CTYPE1 type on Windows is not what Unicode's category gives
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
}
