/* Prints what the running Windows' 32-bit msvcrt and ucrtbase do on a domain error. */
#include <windows.h>
#include <stdint.h>
#include <stdio.h>
#define SAY printf
#include "crtflags.h"

int main(void)
{
    unsigned lacking = crt_domain_flags();
    printf("%u values other than the negative NaN, %u without Invalid\n", lacking & 0xffff, lacking >> 16);
    return 0;
}
