/* The tests of ntdll_apitest that build on arm64; testlist.c has the full list. */
#define STANDALONE
#include <apitest.h>

extern void func_RtlLocale(void);
extern void func_RtlReAllocateHeap(void);
extern void func_RtlValidateHeap(void);
extern void func_Win10Exports(void);
extern void func_Wnf(void);

const struct test winetest_testlist[] =
{
    { "RtlLocale",                      func_RtlLocale },
    { "RtlReAllocateHeap",              func_RtlReAllocateHeap },
    { "RtlValidateHeap",                func_RtlValidateHeap },
    { "Win10Exports",                   func_Win10Exports },
    { "Wnf",                            func_Wnf },

    { 0, 0 }
};
