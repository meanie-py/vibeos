
#define STANDALONE
#include <wine/test.h>

extern void func_initializespy(void);
extern void func_PropertySetString(void);

const struct test winetest_testlist[] =
{
    { "initializespy", func_initializespy },
    { "PropertySetString", func_PropertySetString },

    { 0, 0 }
};
