/* d2d1 is Rust (sdk/lib/rust/d2d1-rust); a CMake target needs one TU. */
typedef int d2d1_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char d2d1_export_anchor_0 __asm__("_D2D1ConvertColorSpace@12");
extern char d2d1_export_anchor_1 __asm__("_D2D1CreateDevice@12");
extern char d2d1_export_anchor_2 __asm__("_D2D1CreateFactory@16");
extern char d2d1_export_anchor_3 __asm__("_D2D1InvertMatrix@4");
extern char d2d1_export_anchor_4 __asm__("_D2D1IsMatrixInvertible@4");
extern char d2d1_export_anchor_5 __asm__("_D2D1MakeRotateMatrix@16");
extern char d2d1_export_anchor_6 __asm__("_D2D1MakeSkewMatrix@20");
extern char d2d1_export_anchor_7 __asm__("_D2D1SinCos@12");
extern char d2d1_export_anchor_8 __asm__("_D2D1Tan@4");
extern char d2d1_export_anchor_9 __asm__("_D2D1Vec3Length@12");
__attribute__((used)) static const void *const d2d1_export_anchors[] = {
    &d2d1_export_anchor_0,
    &d2d1_export_anchor_1,
    &d2d1_export_anchor_2,
    &d2d1_export_anchor_3,
    &d2d1_export_anchor_4,
    &d2d1_export_anchor_5,
    &d2d1_export_anchor_6,
    &d2d1_export_anchor_7,
    &d2d1_export_anchor_8,
    &d2d1_export_anchor_9,
    0,
};
#elif defined(__x86_64__)
extern char d2d1_export_anchor_0 __asm__("D2D1ConvertColorSpace");
extern char d2d1_export_anchor_1 __asm__("D2D1CreateDevice");
extern char d2d1_export_anchor_2 __asm__("D2D1CreateFactory");
extern char d2d1_export_anchor_3 __asm__("D2D1InvertMatrix");
extern char d2d1_export_anchor_4 __asm__("D2D1IsMatrixInvertible");
extern char d2d1_export_anchor_5 __asm__("D2D1MakeRotateMatrix");
extern char d2d1_export_anchor_6 __asm__("D2D1MakeSkewMatrix");
extern char d2d1_export_anchor_7 __asm__("D2D1SinCos");
extern char d2d1_export_anchor_8 __asm__("D2D1Tan");
extern char d2d1_export_anchor_9 __asm__("D2D1Vec3Length");
__attribute__((used)) static const void *const d2d1_export_anchors[] = {
    &d2d1_export_anchor_0,
    &d2d1_export_anchor_1,
    &d2d1_export_anchor_2,
    &d2d1_export_anchor_3,
    &d2d1_export_anchor_4,
    &d2d1_export_anchor_5,
    &d2d1_export_anchor_6,
    &d2d1_export_anchor_7,
    &d2d1_export_anchor_8,
    &d2d1_export_anchor_9,
    0,
};
#elif defined(__aarch64__)
extern char d2d1_export_anchor_0 __asm__("D2D1ConvertColorSpace");
extern char d2d1_export_anchor_1 __asm__("D2D1CreateDevice");
extern char d2d1_export_anchor_2 __asm__("D2D1CreateFactory");
extern char d2d1_export_anchor_3 __asm__("D2D1InvertMatrix");
extern char d2d1_export_anchor_4 __asm__("D2D1IsMatrixInvertible");
extern char d2d1_export_anchor_5 __asm__("D2D1MakeRotateMatrix");
extern char d2d1_export_anchor_6 __asm__("D2D1MakeSkewMatrix");
extern char d2d1_export_anchor_7 __asm__("D2D1SinCos");
extern char d2d1_export_anchor_8 __asm__("D2D1Tan");
extern char d2d1_export_anchor_9 __asm__("D2D1Vec3Length");
__attribute__((used)) static const void *const d2d1_export_anchors[] = {
    &d2d1_export_anchor_0,
    &d2d1_export_anchor_1,
    &d2d1_export_anchor_2,
    &d2d1_export_anchor_3,
    &d2d1_export_anchor_4,
    &d2d1_export_anchor_5,
    &d2d1_export_anchor_6,
    &d2d1_export_anchor_7,
    &d2d1_export_anchor_8,
    &d2d1_export_anchor_9,
    0,
};
#endif
