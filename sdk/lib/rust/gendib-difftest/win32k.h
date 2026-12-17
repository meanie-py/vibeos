/* Host fixture for the generated dib{8,16,32}gen.c: just the names they use, with the
 * layouts src/lib.rs's #[repr(C)] twins share. ULONG/LONG are fixed 32-bit here (the
 * host's `long` is 64-bit). */
#pragma once
#include <stdint.h>
#include <string.h>

typedef uint32_t ULONG, *PULONG;
typedef int32_t LONG;
typedef uint16_t USHORT, *PUSHORT;
typedef uint8_t UCHAR, *PUCHAR, BYTE, *PBYTE, BOOLEAN;
typedef uintptr_t ULONG_PTR;
typedef void *PVOID;
typedef ULONG ROP4;
typedef ULONG FLONG;
#define TRUE 1
#define NULL ((void *)0)

typedef struct { LONG cx, cy; } SIZEL;
typedef struct { LONG x, y; } POINTL;
typedef struct { LONG left, top, right, bottom; } RECTL;
typedef struct { SIZEL sizlBitmap; PVOID pvScan0; LONG lDelta; ULONG iBitmapFormat; } SURFOBJ;
typedef struct { FLONG flXlate; ULONG Salt; } XLATEOBJ;
typedef struct { ULONG iSolidColor; } BRUSHOBJ;
typedef struct _BLTINFO
{
    SURFOBJ *DestSurface;
    SURFOBJ *SourceSurface;
    SURFOBJ *PatternSurface;
    XLATEOBJ *XlateSourceToDest;
    RECTL DestRect;
    POINTL SourcePoint;
    BRUSHOBJ *Brush;
    POINTL BrushOrigin;
    ROP4 Rop4;
} BLTINFO, *PBLTINFO;

#define BMF_1BPP 1
#define BMF_4BPP 2
#define BMF_8BPP 3
#define BMF_16BPP 4
#define BMF_24BPP 5
#define BMF_32BPP 6
#define XO_TRIVIAL 1

/* gdi/eng/inteng.h */
#define ROP4_USES_SOURCE(Rop4)  ((((Rop4) & 0xCCCC) >> 2) != ((Rop4) & 0x3333))
#define ROP4_USES_PATTERN(Rop4) ((((Rop4) & 0xF0F0) >> 4) != ((Rop4) & 0x0F0F))
#define RtlMoveMemory(d, s, n) memmove((d), (s), (n))

/* Shared with the Rust side (src/lib.rs): one implementation, so only the generated
 * routines are under test. */
ULONG XLATEOBJ_iXlate(XLATEOBJ *pxlo, ULONG iColor);
ULONG DIB_DoRop(ULONG Rop, ULONG Dest, ULONG Source, ULONG Pattern);
ULONG harness_GetSourceIndex(SURFOBJ *pso, LONG x, LONG y);
#define DIB_GetSourceIndex(s, x, y) harness_GetSourceIndex((s), (x), (y))
BOOLEAN DIB_8BPP_ColorFill(SURFOBJ *pso, RECTL *prcl, ULONG color);
BOOLEAN DIB_16BPP_ColorFill(SURFOBJ *pso, RECTL *prcl, ULONG color);
BOOLEAN DIB_32BPP_ColorFill(SURFOBJ *pso, RECTL *prcl, ULONG color);
