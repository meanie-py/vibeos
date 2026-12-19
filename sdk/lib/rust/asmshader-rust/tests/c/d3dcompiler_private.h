/* Host stand-in for d3dcompiler_private.h: just what asmshader.y / asmshader.l use, so the
 * bison/flex C compiles with the system compiler. The enums are NOT written here: the test
 * extracts them from the real header into bwriter_enums.h, so they cannot drift. */
#ifndef ASMSHADER_HOST_PRIVATE_H
#define ASMSHADER_HOST_PRIVATE_H

#include <stdarg.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef int BOOL;
#define TRUE 1
#define FALSE 0
#define WINAPIV
#define ZeroMemory(p, n) memset((p), 0, (n))

#include "bwriter_enums.h"

#define MAX_SRC_REGS 4
#define SWIZZLE_ERR ~0U

struct shader_reg
{
    uint32_t type;
    unsigned int regnum;
    struct shader_reg *rel_reg;
    uint32_t srcmod;
    union
    {
        uint32_t swizzle;
        uint32_t writemask;
    };
};

struct bwriter_shader
{
    enum shader_type type;
    unsigned char major_version, minor_version;
};

struct instruction;
struct asm_parser;

struct rel_reg
{
    BOOL has_rel_reg;
    uint32_t type;
    uint32_t additional_offset;
    uint32_t rel_regnum;
    uint32_t swizzle;
};

struct src_regs
{
    struct shader_reg reg[MAX_SRC_REGS];
    unsigned int count;
};

struct asmparser_backend
{
    void (*constF)(struct asm_parser *This, uint32_t reg, float x, float y, float z, float w);
    void (*constI)(struct asm_parser *This, uint32_t reg, int x, int y, int z, int w);
    void (*constB)(struct asm_parser *This, uint32_t reg, BOOL x);
    void (*dstreg)(struct asm_parser *This, struct instruction *instr, const struct shader_reg *dst);
    void (*srcreg)(struct asm_parser *This, struct instruction *instr, int num, const struct shader_reg *src);
    void (*predicate)(struct asm_parser *This, const struct shader_reg *predicate);
    void (*coissue)(struct asm_parser *This);
    void (*dcl_output)(struct asm_parser *This, uint32_t usage, uint32_t num, const struct shader_reg *reg);
    void (*dcl_input)(struct asm_parser *This, uint32_t usage, uint32_t num, uint32_t mod, const struct shader_reg *reg);
    void (*dcl_sampler)(struct asm_parser *This, uint32_t samptype, uint32_t mod, uint32_t regnum, unsigned int line_no);
    void (*end)(struct asm_parser *This);
    void (*instr)(struct asm_parser *parser, uint32_t opcode, uint32_t mod, uint32_t shift,
            enum bwriter_comparison_type comp, const struct shader_reg *dst,
            const struct src_regs *srcs, int expectednsrcs);
};

struct compilation_messages
{
    char *string;
    unsigned int size;
    unsigned int capacity;
};

struct asm_parser
{
    const struct asmparser_backend *funcs;
    struct bwriter_shader *shader;
    unsigned int m3x3pad_count;
    enum parse_status status;
    struct compilation_messages messages;
    unsigned int line_no;
};

extern struct asm_parser asm_ctx;

void create_vs10_parser(struct asm_parser *ret);
void create_vs11_parser(struct asm_parser *ret);
void create_vs20_parser(struct asm_parser *ret);
void create_vs2x_parser(struct asm_parser *ret);
void create_vs30_parser(struct asm_parser *ret);
void create_ps10_parser(struct asm_parser *ret);
void create_ps11_parser(struct asm_parser *ret);
void create_ps12_parser(struct asm_parser *ret);
void create_ps13_parser(struct asm_parser *ret);
void create_ps14_parser(struct asm_parser *ret);
void create_ps20_parser(struct asm_parser *ret);
void create_ps2x_parser(struct asm_parser *ret);
void create_ps30_parser(struct asm_parser *ret);

struct bwriter_shader *parse_asm_shader(char **messages);
void SlDeleteShader(struct bwriter_shader *shader);
void compilation_message(struct compilation_messages *msg, const char *fmt, va_list args);
const char *debug_print_srcmod(uint32_t mod);

static inline void set_parse_status(enum parse_status *current, enum parse_status update)
{
    if (update == PARSE_ERR)
        *current = PARSE_ERR;
    else if (update == PARSE_WARN && *current == PARSE_SUCCESS)
        *current = PARSE_WARN;
}

#endif
