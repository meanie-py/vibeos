#define STANDALONE
#include <wine/test.h>

extern void func_Extract(void);
extern void func_FDICopy(void);

const struct test winetest_testlist[] =
{
    { "Extract", func_Extract },
    { "FDICopy", func_FDICopy },
    { 0, 0 }
};
