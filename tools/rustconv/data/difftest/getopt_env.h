/* c_prelude for getopt.json: what getopt.c and the reference wrapper need from the
 * environment that the host headers do not declare. getopt_env.c defines both. */
#include <stdint.h>
char ***__p___argv(void);
#define __argv (*__p___argv()) /* msvcrt's spelling; getopt.c reads __argv[0] as __progname */
uint64_t getopt_drive(uint32_t case_id, uint32_t step, uint32_t mode);
