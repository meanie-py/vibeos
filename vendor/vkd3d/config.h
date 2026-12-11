#define PACKAGE_NAME "vkd3d"
#define PACKAGE_STRING "vkd3d 2.2"
#define PACKAGE_VERSION "2.2"
#ifdef __REACTOS__
#include <limits.h>
#ifndef PATH_MAX
#define PATH_MAX 260
#endif
#else
#define PATH_MAX 1024
#endif
#define SONAME_LIBVULKAN "vulkan-1.dll"
#ifdef __REACTOS__
/* Our crt math.h predates C99; vkd3d 2.x folds fma/fmaf/truncf constants.
 * They link from ucrtbase (msvcrt lacks them). */
double __cdecl fma(double, double, double);
float __cdecl fmaf(float, float, float);
float __cdecl truncf(float);
#endif
#ifdef __REACTOS__
/* msvcrt (0x502) has _strtod_l, not _strtof_l */
#define HAVE__STRTOD_L 1
#else
#define HAVE__STRTOF_L 1
#endif
