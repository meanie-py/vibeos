#define STANDALONE
#include <apitest.h>

extern void func_NDRCContext(void);

const struct test winetest_testlist[] =
{
    { "NDRCContext", func_NDRCContext },
    { 0, 0 }
};
