/*
 * Host environment for getopt.json, linked into BOTH the genuine-C and the Rust executable.
 *
 * getopt's contract is argv in, process-global state out (optind/optarg/optopt plus an argv
 * the GNU-style permutation rearranges), which the contract format's scalar arguments cannot
 * express. So the graded function is getopt_drive below: ONE copy, compiled once, whose
 * `getopt`/`getopt_long` calls bind to the C implementation in one executable and to the Rust
 * one in the other. Nothing in it is reimplemented per side.
 *
 * getopt_drive(case_id, step, mode) builds a fresh argv for case `case_id`, resets getopt's
 * state the way the source supports (optind = 1, optreset = 1 clears `place` and the
 * non-option span), calls getopt (or getopt_long, mode bit 1) up to `step` times, stopping at
 * the first -1, and packs the LAST call's observation into the result:
 *   bits  0-15  return value (low 16 bits)
 *   bits 16-23  optind
 *   bits 24-31  optopt (low 8 bits)
 *   bits 32-39  optarg's argv string (0xff = NULL, 0xfe = outside every argv string)
 *   bits 40-47  optarg's byte offset in that string
 *   bits 48-55  getopt_long's *longindex (0xff = untouched)
 *   bits 56-63  calls made
 * The probe adds what the return value cannot carry: the final argv ORDER (permutation),
 * the long-option flag cell, and an FNV-1a hash and count of every warning text.
 *
 * Warnings: C's static warnx in getopt.c ends in vfprintf(stderr, fmt, ap), which this file
 * defines; the Rust side calls the external `warnx` (in the shipped build, the generated
 * rust_varargs_shim.c trampoline into Rust's warnx_v), defined here. Both format the same
 * fmt/args with note() below, so the message TEXT is compared; the Windows-ABI va_list
 * glue between the shim and warnx_v is not exercised (a SysV va_list is not a char *).
 */
#include <stdarg.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* getopt.h's prototypes, spelled here so the driver needs no Windows header. */
struct option {
    const char *name;
    int has_arg;
    int *flag;
    int val;
};
extern int optind, opterr, optopt, optreset;
extern char *optarg;
int getopt(int, char *const *, const char *);
int getopt_long(int, char *const *, const char *, const struct option *, int *);

#define MAX_ARGS 8
#define MAX_LEN 24

static char store[MAX_ARGS][MAX_LEN];
static char *args[MAX_ARGS + 1];
static int flag_cell;
static uint64_t warn_hash;
static uint32_t warn_count;
static int posixly_correct;

/* argv tables: element 0 is the program name, NULL-terminated. */
static const char *const CASES[][MAX_ARGS] = {
    {"prog", "-a", "-b", "val", "file", NULL},
    {"prog", "-abval", "-c", NULL},
    {"prog", "file1", "-a", "file2", "-b", "x", NULL},
    {"prog", "-x", "-a", NULL},
    {"prog", "-b", NULL},
    {"prog", "--", "-a", "file", NULL},
    {"prog", "-a", "-", "-c", NULL},
    {"prog", "-ac", "-b", NULL},
    {"prog", "file", "-c", "--", "-a", NULL},
    {"prog", NULL},
    {"prog", "--alpha", "--beta=v", "--gamma", "x", NULL},
    {"prog", "--al", "--beta", "v", "--", "y", NULL},
    {"prog", "--bogus", "--alpha=1", "--beta", NULL},
    {"prog", "-b", "-a", "f1", "f2", "-c", NULL},
    {"prog", "f1", "f2", "--gamma=g", "-ab", NULL},
    {"prog", "-cb", "", "-a", NULL},
    /* the option CHARACTER is a '+'/'-' flag: only IGNORE_FIRST's skip keeps it unknown */
    {"prog", "-+", "-a-", "-c", NULL},
};
static const char *const OPTSTRINGS[] = {"ab:c", "+ab:c", "-ab:c", ":ab:c", "ab::c", "+:ab:c"};
#define N_CASES (sizeof(CASES) / sizeof(CASES[0]))
#define N_OPTS (sizeof(OPTSTRINGS) / sizeof(OPTSTRINGS[0]))

static const struct option LONGOPTS[] = {
    {"alpha", 0, NULL, 'A'},
    {"beta", 1, NULL, 'B'},
    {"gamma", 2, &flag_cell, 'G'},
    {"alto", 0, NULL, 'L'},
    {NULL, 0, NULL, 0},
};

static void mix(unsigned char c)
{
    warn_hash = (warn_hash ^ c) * 0x100000001b3ull;
}

/* getopt's six message formats use only %c, %s and %.*s. Formatted here (vsnprintf is not
 * an allowed host import); anything else aborts rather than hashing a guess. */
static void note(const char *fmt, va_list ap)
{
    for (const char *f = fmt; *f; f++) {
        if (*f != '%') {
            mix((unsigned char)*f);
            continue;
        }
        f++;
        if (*f == 'c') {
            mix((unsigned char)va_arg(ap, int));
        } else if (*f == 's') {
            for (const char *s = va_arg(ap, const char *); *s; s++)
                mix((unsigned char)*s);
        } else if (f[0] == '.' && f[1] == '*' && f[2] == 's') {
            int n = va_arg(ap, int);
            const char *s = va_arg(ap, const char *);
            for (int i = 0; i < n && s[i]; i++)
                mix((unsigned char)s[i]);
            f += 2;
        } else if (*f == '%') {
            mix('%');
        } else {
            abort();
        }
    }
    mix(0xff);
    warn_count++;
}

/* C side: getopt.c's static warnx -> _vwarnx -> fprintf/vfprintf(stderr, ..). */
int vfprintf(FILE *stream, const char *fmt, va_list ap)
{
    (void)stream;
    note(fmt, ap);
    return 0;
}
int fprintf(FILE *stream, const char *fmt, ...)
{
    (void)stream;
    (void)fmt;
    return 0; /* the "%s: " progname prefix and "\n" carry no option semantics */
}

/* Rust side: the external warnx the shipped varargs shim provides. */
void warnx(const char *fmt, ...)
{
    va_list ap;
    va_start(ap, fmt);
    note(fmt, ap);
    va_end(ap);
}

char *getenv(const char *name)
{
    return posixly_correct && strcmp(name, "POSIXLY_CORRECT") == 0 ? "1" : NULL;
}

/* __argv / __progname: only the (no-op) prefix line reads it. */
static char *prog_argv[] = {"prog", NULL};
char ***__p___argv(void) { static char **p = prog_argv; return &p; }
FILE *__iob_func(void) { static FILE *none; return (FILE *)&none; }

static uint64_t where(const char *p)
{
    if (!p)
        return 0xff;
    for (int i = 0; i < MAX_ARGS; i++)
        if (p >= store[i] && p < store[i] + MAX_LEN)
            return (uint64_t)i | ((uint64_t)(p - store[i]) << 8);
    return 0xfe;
}

uint64_t getopt_drive(uint32_t case_id, uint32_t step, uint32_t mode)
{
    const char *const *src = CASES[case_id / N_OPTS % N_CASES];
    const char *opts = OPTSTRINGS[case_id % N_OPTS];
    int argc = 0, longindex = -1, ret = 0;
    uint32_t calls = 0;
    memset(store, 0, sizeof store);
    while (argc < MAX_ARGS && src[argc]) {
        strncpy(store[argc], src[argc], MAX_LEN - 1);
        args[argc] = store[argc];
        argc++;
    }
    args[argc] = NULL;
    flag_cell = 0;
    posixly_correct = (mode >> 2) & 1;
    opterr = mode & 1;
    optind = 1;
    optreset = 1;
    optarg = NULL;
    optopt = '?';
    for (uint32_t k = 0; k < step % 10 + 1; k++) {
        ret = (mode & 2) ? getopt_long(argc, args, opts, LONGOPTS, &longindex)
                         : getopt(argc, args, opts);
        calls++;
        if (ret == -1)
            break;
    }
    return ((uint64_t)(uint16_t)ret) | ((uint64_t)(uint8_t)optind << 16) |
           ((uint64_t)(uint8_t)optopt << 24) | (where(optarg) << 32) |
           ((uint64_t)(uint8_t)longindex << 48) | ((uint64_t)(uint8_t)calls << 56);
}

void getopt_probe_reset(void)
{
    warn_hash = 0xcbf29ce484222325ull;
    warn_count = 0;
}

uint64_t getopt_probe_read(void)
{
    uint64_t order = 0;
    for (int i = 0; i < MAX_ARGS && args[i]; i++)
        order |= (uint64_t)(where(args[i]) & 7) << (3 * i);
    return order ^ ((uint64_t)(uint8_t)flag_cell << 24) ^ ((uint64_t)warn_count << 32) ^
           (warn_hash & 0xffffffff00000000ull);
}
