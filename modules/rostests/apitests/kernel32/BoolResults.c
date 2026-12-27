/*
 * PROJECT:     ReactOS API tests
 * LICENSE:     GPL-2.0-or-later (https://spdx.org/licenses/GPL-2.0-or-later)
 * PURPOSE:     Functions whose ntdll counterpart returns a BOOLEAN set all 32 bits of their BOOL
 */

#include "precomp.h"

START_TEST(BoolResults)
{
    static const SIZE_T Sizes[] = { 0, 1, 16, 100, 1000, 5000, 70000, 600000, 2000000 };
    BOOL (WINAPI *pGetProductInfo)(DWORD, DWORD, DWORD, DWORD, PDWORD);
    HANDLE Heap = HeapCreate(0, 0, 0);
    DWORD Type;
    ULONG i;
    PVOID p;

    ok(Heap != NULL, "HeapCreate failed\n");
    for (i = 0; i < RTL_NUMBER_OF(Sizes); i++)
    {
        p = HeapAlloc(GetProcessHeap(), 0, Sizes[i]);
        ok(p != NULL, "No memory for %lu bytes\n", (ULONG)Sizes[i]);
        ok_int(HeapFree(GetProcessHeap(), 0, p), TRUE);

        p = HeapAlloc(Heap, HEAP_NO_SERIALIZE, Sizes[i]);
        ok(p != NULL, "No memory for %lu bytes\n", (ULONG)Sizes[i]);
        ok_int(HeapFree(Heap, HEAP_NO_SERIALIZE, p), TRUE);
    }
    ok_int(HeapFree(GetProcessHeap(), 0, NULL), TRUE);
    ok_int(HeapLock(Heap), TRUE);
    ok_int(HeapUnlock(Heap), TRUE);
    ok_int(HeapValidate(Heap, 0, NULL), TRUE);
    ok_int(HeapDestroy(Heap), TRUE);

    pGetProductInfo = (PVOID)GetProcAddress(GetModuleHandleW(L"kernel32"), "GetProductInfo");
    if (!pGetProductInfo)
    {
        skip("No GetProductInfo\n");
        return;
    }
    ok_int(pGetProductInfo(6, 1, 0, 0, &Type), TRUE);
    ok_int(pGetProductInfo(5, 1, 0, 0, &Type), FALSE);
}
