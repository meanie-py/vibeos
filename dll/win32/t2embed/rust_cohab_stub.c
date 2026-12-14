/* t2embed is Rust (sdk/lib/rust/t2embed-rust); a CMake target needs one TU. */
typedef int t2embed_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char t2embed_export_anchor_0 __asm__("_TTCharToUnicode@24");
extern char t2embed_export_anchor_1 __asm__("_TTDeleteEmbeddedFont@12");
extern char t2embed_export_anchor_2 __asm__("_TTEmbedFont@44");
extern char t2embed_export_anchor_3 __asm__("_TTEmbedFontEx@44");
extern char t2embed_export_anchor_4 __asm__("_TTEmbedFontFromFileA@52");
extern char t2embed_export_anchor_5 __asm__("_TTEnableEmbeddingForFacename@8");
extern char t2embed_export_anchor_6 __asm__("_TTGetEmbeddedFontInfo@28");
extern char t2embed_export_anchor_7 __asm__("_TTGetEmbeddingType@8");
extern char t2embed_export_anchor_8 __asm__("_TTGetNewFontName@20");
extern char t2embed_export_anchor_9 __asm__("_TTIsEmbeddingEnabled@8");
extern char t2embed_export_anchor_10 __asm__("_TTIsEmbeddingEnabledForFacename@8");
extern char t2embed_export_anchor_11 __asm__("_TTLoadEmbeddedFont@40");
extern char t2embed_export_anchor_12 __asm__("_TTRunValidationTests@8");
extern char t2embed_export_anchor_13 __asm__("_TTRunValidationTestsEx@8");
__attribute__((used)) static const void *const t2embed_export_anchors[] = {
    &t2embed_export_anchor_0,
    &t2embed_export_anchor_1,
    &t2embed_export_anchor_2,
    &t2embed_export_anchor_3,
    &t2embed_export_anchor_4,
    &t2embed_export_anchor_5,
    &t2embed_export_anchor_6,
    &t2embed_export_anchor_7,
    &t2embed_export_anchor_8,
    &t2embed_export_anchor_9,
    &t2embed_export_anchor_10,
    &t2embed_export_anchor_11,
    &t2embed_export_anchor_12,
    &t2embed_export_anchor_13,
    0,
};
#elif defined(__x86_64__)
extern char t2embed_export_anchor_0 __asm__("TTCharToUnicode");
extern char t2embed_export_anchor_1 __asm__("TTDeleteEmbeddedFont");
extern char t2embed_export_anchor_2 __asm__("TTEmbedFont");
extern char t2embed_export_anchor_3 __asm__("TTEmbedFontEx");
extern char t2embed_export_anchor_4 __asm__("TTEmbedFontFromFileA");
extern char t2embed_export_anchor_5 __asm__("TTEnableEmbeddingForFacename");
extern char t2embed_export_anchor_6 __asm__("TTGetEmbeddedFontInfo");
extern char t2embed_export_anchor_7 __asm__("TTGetEmbeddingType");
extern char t2embed_export_anchor_8 __asm__("TTGetNewFontName");
extern char t2embed_export_anchor_9 __asm__("TTIsEmbeddingEnabled");
extern char t2embed_export_anchor_10 __asm__("TTIsEmbeddingEnabledForFacename");
extern char t2embed_export_anchor_11 __asm__("TTLoadEmbeddedFont");
extern char t2embed_export_anchor_12 __asm__("TTRunValidationTests");
extern char t2embed_export_anchor_13 __asm__("TTRunValidationTestsEx");
__attribute__((used)) static const void *const t2embed_export_anchors[] = {
    &t2embed_export_anchor_0,
    &t2embed_export_anchor_1,
    &t2embed_export_anchor_2,
    &t2embed_export_anchor_3,
    &t2embed_export_anchor_4,
    &t2embed_export_anchor_5,
    &t2embed_export_anchor_6,
    &t2embed_export_anchor_7,
    &t2embed_export_anchor_8,
    &t2embed_export_anchor_9,
    &t2embed_export_anchor_10,
    &t2embed_export_anchor_11,
    &t2embed_export_anchor_12,
    &t2embed_export_anchor_13,
    0,
};
#elif defined(__aarch64__)
extern char t2embed_export_anchor_0 __asm__("TTCharToUnicode");
extern char t2embed_export_anchor_1 __asm__("TTDeleteEmbeddedFont");
extern char t2embed_export_anchor_2 __asm__("TTEmbedFont");
extern char t2embed_export_anchor_3 __asm__("TTEmbedFontEx");
extern char t2embed_export_anchor_4 __asm__("TTEmbedFontFromFileA");
extern char t2embed_export_anchor_5 __asm__("TTEnableEmbeddingForFacename");
extern char t2embed_export_anchor_6 __asm__("TTGetEmbeddedFontInfo");
extern char t2embed_export_anchor_7 __asm__("TTGetEmbeddingType");
extern char t2embed_export_anchor_8 __asm__("TTGetNewFontName");
extern char t2embed_export_anchor_9 __asm__("TTIsEmbeddingEnabled");
extern char t2embed_export_anchor_10 __asm__("TTIsEmbeddingEnabledForFacename");
extern char t2embed_export_anchor_11 __asm__("TTLoadEmbeddedFont");
extern char t2embed_export_anchor_12 __asm__("TTRunValidationTests");
extern char t2embed_export_anchor_13 __asm__("TTRunValidationTestsEx");
__attribute__((used)) static const void *const t2embed_export_anchors[] = {
    &t2embed_export_anchor_0,
    &t2embed_export_anchor_1,
    &t2embed_export_anchor_2,
    &t2embed_export_anchor_3,
    &t2embed_export_anchor_4,
    &t2embed_export_anchor_5,
    &t2embed_export_anchor_6,
    &t2embed_export_anchor_7,
    &t2embed_export_anchor_8,
    &t2embed_export_anchor_9,
    &t2embed_export_anchor_10,
    &t2embed_export_anchor_11,
    &t2embed_export_anchor_12,
    &t2embed_export_anchor_13,
    0,
};
#endif
