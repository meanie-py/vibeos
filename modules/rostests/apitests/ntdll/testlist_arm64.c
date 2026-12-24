/* The tests of ntdll_apitest that build on arm64; testlist.c has the full list. */
#define STANDALONE
#include <apitest.h>

extern void func_RtlLocale(void);
extern void func_Win10Exports(void);

const struct test winetest_testlist[] =
{
    { "RtlLocale",                      func_RtlLocale },
    { "Win10Exports",                   func_Win10Exports },

    { 0, 0 }
};
