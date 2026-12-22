/* The rows both sides evaluate: Windows' own DLLs (probe.c under `vibeos-cli winref run`) and
 * ours. One generator, so a row means the same inputs everywhere. */
#include <stdint.h>
typedef union { double d; uint64_t u; } du;

static const uint64_t SPECIAL[] = {
    0x0000000000000000ull, 0x8000000000000000ull, /* +-0 */
    0x0000000000000001ull, 0x8000000000000001ull, /* smallest subnormal */
    0x000fffffffffffffull, 0x0010000000000000ull, /* largest subnormal, smallest normal */
    0x3fe0000000000000ull, 0xbfe0000000000000ull, /* +-0.5 */
    0x3fefffffffffffffull, 0x3ff0000000000000ull, 0xbff0000000000000ull, 0x3ff0000000000001ull,
    0x4000000000000000ull, 0xc000000000000000ull, 0x4008000000000000ull, 0xc008000000000000ull,
    0x4004000000000000ull, 0xc004000000000000ull, /* +-2.5 */
    0x4024000000000000ull, 0x4340000000000000ull, 0x433fffffffffffffull, 0xc33fffffffffffffull,
    0x43e0000000000000ull, 0xc3e0000000000000ull, /* +-2^63, pow_asm.s's integer-path limit */
    0x7fefffffffffffffull, 0xffefffffffffffffull, 0x7ff0000000000000ull, 0xfff0000000000000ull,
    0x7ff8000000000000ull, 0xfff8000000000000ull, 0x7ff8000000001234ull, 0x7ff0000000000001ull,
};
#define NSPECIAL (sizeof(SPECIAL) / sizeof(SPECIAL[0]))
#define NRANDOM 1500
#define NROWS (NSPECIAL * NSPECIAL + NRANDOM)

static uint64_t rng_s;
static uint64_t rng(void) /* splitmix64 */
{
    uint64_t z = (rng_s += 0x9e3779b97f4a7c15ull);
    z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9ull;
    z = (z ^ (z >> 27)) * 0x94d049bb133111ebull;
    return z ^ (z >> 31);
}

/* Bits, not doubles: an x87 load/store would quiet the signalling NaN row. */
static void row(unsigned i, uint64_t *x, uint64_t *y)
{
    if (i < NSPECIAL * NSPECIAL) { *x = SPECIAL[i / NSPECIAL]; *y = SPECIAL[i % NSPECIAL]; return; }
    i -= NSPECIAL * NSPECIAL;
    rng_s = 0x76696265ull + i * 0x1000ull;
    uint64_t m = rng() >> 12, n = rng() >> 12, e = rng();
    switch (i % 3) {
    case 0: /* x in [2^-8, 2^8), y in +-[2^-4, 2^7): ordinary values, some over/underflow */
        *x = ((1023 - 8 + e % 16) << 52) | m;
        *y = ((e >> 63) << 63) | ((1023 - 4 + (e >> 8) % 11) << 52) | n;
        break;
    case 1: /* x near 1, large y: the hard case for log(x) accuracy */
        *x = ((e & 1) ? 0x3ff0000000000000ull : 0x3fe0000000000000ull) | ((e & 1) ? m >> (8 + (e >> 1) % 24) : (m | 0x000ff00000000000ull));
        *y = ((e >> 63) << 63) | ((1023 + 4 + (e >> 8) % 12) << 52) | n;
        break;
    default: { /* +-x to an integer power, |n| < 64: pow_asm.s's square-and-multiply path */
        du k; k.d = (double)((int)((e >> 8) % 127) - 63);
        *x = ((e >> 63) << 63) | ((1023 - 6 + e % 12) << 52) | m;
        *y = k.u;
    } }
}
