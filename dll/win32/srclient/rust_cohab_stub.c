/* srclient is Rust (sdk/lib/rust/srclient-rust); a CMake target needs one TU. */
typedef int srclient_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char srclient_export_anchor_0 __asm__("_SRRemoveRestorePoint@4");
extern char srclient_export_anchor_1 __asm__("_SRSetRestorePointA@8");
extern char srclient_export_anchor_2 __asm__("_SRSetRestorePointW@8");
__attribute__((used)) static const void *const srclient_export_anchors[] = {
    &srclient_export_anchor_0,
    &srclient_export_anchor_1,
    &srclient_export_anchor_2,
    0,
};
#elif defined(__x86_64__)
extern char srclient_export_anchor_0 __asm__("SRRemoveRestorePoint");
extern char srclient_export_anchor_1 __asm__("SRSetRestorePointA");
extern char srclient_export_anchor_2 __asm__("SRSetRestorePointW");
__attribute__((used)) static const void *const srclient_export_anchors[] = {
    &srclient_export_anchor_0,
    &srclient_export_anchor_1,
    &srclient_export_anchor_2,
    0,
};
#elif defined(__aarch64__)
extern char srclient_export_anchor_0 __asm__("SRRemoveRestorePoint");
extern char srclient_export_anchor_1 __asm__("SRSetRestorePointA");
extern char srclient_export_anchor_2 __asm__("SRSetRestorePointW");
__attribute__((used)) static const void *const srclient_export_anchors[] = {
    &srclient_export_anchor_0,
    &srclient_export_anchor_1,
    &srclient_export_anchor_2,
    0,
};
#endif
