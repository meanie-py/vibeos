/* iernonce is Rust (sdk/lib/rust/iernonce-rust); a CMake target needs one TU. */
typedef int iernonce_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char iernonce_export_anchor_0 __asm__("_InitCallback@8");
extern char iernonce_export_anchor_1 __asm__("_RunOnceExProcess@16");
__attribute__((used)) static const void *const iernonce_export_anchors[] = {
    &iernonce_export_anchor_0,
    &iernonce_export_anchor_1,
    0,
};
#elif defined(__x86_64__)
extern char iernonce_export_anchor_0 __asm__("InitCallback");
extern char iernonce_export_anchor_1 __asm__("RunOnceExProcess");
__attribute__((used)) static const void *const iernonce_export_anchors[] = {
    &iernonce_export_anchor_0,
    &iernonce_export_anchor_1,
    0,
};
#elif defined(__aarch64__)
extern char iernonce_export_anchor_0 __asm__("InitCallback");
extern char iernonce_export_anchor_1 __asm__("RunOnceExProcess");
__attribute__((used)) static const void *const iernonce_export_anchors[] = {
    &iernonce_export_anchor_0,
    &iernonce_export_anchor_1,
    0,
};
#endif
