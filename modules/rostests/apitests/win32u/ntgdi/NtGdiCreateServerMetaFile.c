/*
 * PROJECT:     ReactOS api tests
 * LICENSE:     LGPL-2.0-or-later (https://spdx.org/licenses/LGPL-2.0-or-later)
 * PURPOSE:     Test for NtGdiCreateServerMetaFile
 */

#include "../win32nt.h"

START_TEST(NtGdiCreateServerMetaFile)
{
    static const ULONG Types[] = { GDITAG_TYPE_EMF, GDITAG_TYPE_MFP };
    BYTE Data[16] = { 1, 2, 3 };
    HANDLE hmo;
    INT i;

    for (i = 0; i < _countof(Types); i++)
    {
        hmo = NtGdiCreateServerMetaFile(Types[i], sizeof(Data), Data, MM_ANISOTROPIC, 1, 1);
        ok(hmo != NULL, "type %d: no object\n", i);

        /* An object without data */
        hmo = NtGdiCreateServerMetaFile(Types[i], 0, Data, MM_ANISOTROPIC, 1, 1);
        ok(hmo != NULL, "type %d: no object\n", i);

        /* Lengths that don't fit an object */
        ok_hdl(NtGdiCreateServerMetaFile(Types[i], 0xFFFFFFFF, Data, MM_ANISOTROPIC, 1, 1), NULL);
        ok_hdl(NtGdiCreateServerMetaFile(Types[i], 0xFFFFFFE0, Data, MM_ANISOTROPIC, 1, 1), NULL);
    }
}
