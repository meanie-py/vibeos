/* msdmo is Rust (sdk/lib/rust/msdmo-rust); a CMake target needs one TU. */
typedef int msdmo_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char msdmo_export_anchor_0 __asm__("_DMOEnum@28");
extern char msdmo_export_anchor_1 __asm__("_DMOGetName@8");
extern char msdmo_export_anchor_2 __asm__("_DMOGetTypes@28");
extern char msdmo_export_anchor_3 __asm__("_DMORegister@32");
extern char msdmo_export_anchor_4 __asm__("_DMOUnregister@8");
extern char msdmo_export_anchor_5 __asm__("_MoCopyMediaType@8");
extern char msdmo_export_anchor_6 __asm__("_MoCreateMediaType@8");
extern char msdmo_export_anchor_7 __asm__("_MoDeleteMediaType@4");
extern char msdmo_export_anchor_8 __asm__("_MoDuplicateMediaType@8");
extern char msdmo_export_anchor_9 __asm__("_MoFreeMediaType@4");
extern char msdmo_export_anchor_10 __asm__("_MoInitMediaType@8");
__attribute__((used)) static const void *const msdmo_export_anchors[] = {
    &msdmo_export_anchor_0,
    &msdmo_export_anchor_1,
    &msdmo_export_anchor_2,
    &msdmo_export_anchor_3,
    &msdmo_export_anchor_4,
    &msdmo_export_anchor_5,
    &msdmo_export_anchor_6,
    &msdmo_export_anchor_7,
    &msdmo_export_anchor_8,
    &msdmo_export_anchor_9,
    &msdmo_export_anchor_10,
    0,
};
#elif defined(__x86_64__)
extern char msdmo_export_anchor_0 __asm__("DMOEnum");
extern char msdmo_export_anchor_1 __asm__("DMOGetName");
extern char msdmo_export_anchor_2 __asm__("DMOGetTypes");
extern char msdmo_export_anchor_3 __asm__("DMORegister");
extern char msdmo_export_anchor_4 __asm__("DMOUnregister");
extern char msdmo_export_anchor_5 __asm__("MoCopyMediaType");
extern char msdmo_export_anchor_6 __asm__("MoCreateMediaType");
extern char msdmo_export_anchor_7 __asm__("MoDeleteMediaType");
extern char msdmo_export_anchor_8 __asm__("MoDuplicateMediaType");
extern char msdmo_export_anchor_9 __asm__("MoFreeMediaType");
extern char msdmo_export_anchor_10 __asm__("MoInitMediaType");
__attribute__((used)) static const void *const msdmo_export_anchors[] = {
    &msdmo_export_anchor_0,
    &msdmo_export_anchor_1,
    &msdmo_export_anchor_2,
    &msdmo_export_anchor_3,
    &msdmo_export_anchor_4,
    &msdmo_export_anchor_5,
    &msdmo_export_anchor_6,
    &msdmo_export_anchor_7,
    &msdmo_export_anchor_8,
    &msdmo_export_anchor_9,
    &msdmo_export_anchor_10,
    0,
};
#elif defined(__aarch64__)
extern char msdmo_export_anchor_0 __asm__("DMOEnum");
extern char msdmo_export_anchor_1 __asm__("DMOGetName");
extern char msdmo_export_anchor_2 __asm__("DMOGetTypes");
extern char msdmo_export_anchor_3 __asm__("DMORegister");
extern char msdmo_export_anchor_4 __asm__("DMOUnregister");
extern char msdmo_export_anchor_5 __asm__("MoCopyMediaType");
extern char msdmo_export_anchor_6 __asm__("MoCreateMediaType");
extern char msdmo_export_anchor_7 __asm__("MoDeleteMediaType");
extern char msdmo_export_anchor_8 __asm__("MoDuplicateMediaType");
extern char msdmo_export_anchor_9 __asm__("MoFreeMediaType");
extern char msdmo_export_anchor_10 __asm__("MoInitMediaType");
__attribute__((used)) static const void *const msdmo_export_anchors[] = {
    &msdmo_export_anchor_0,
    &msdmo_export_anchor_1,
    &msdmo_export_anchor_2,
    &msdmo_export_anchor_3,
    &msdmo_export_anchor_4,
    &msdmo_export_anchor_5,
    &msdmo_export_anchor_6,
    &msdmo_export_anchor_7,
    &msdmo_export_anchor_8,
    &msdmo_export_anchor_9,
    &msdmo_export_anchor_10,
    0,
};
#endif
