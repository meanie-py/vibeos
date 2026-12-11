/* profmap is Rust (sdk/lib/rust/profmap-rust); a CMake target needs one TU. */
typedef int profmap_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char profmap_export_anchor_0 __asm__("_DllMain@12");
extern char profmap_export_anchor_1 __asm__("_RemapAndMoveUserA@16");
extern char profmap_export_anchor_2 __asm__("_RemapAndMoveUserW@16");
__attribute__((used)) static const void *const profmap_export_anchors[] = {
    &profmap_export_anchor_0,
    &profmap_export_anchor_1,
    &profmap_export_anchor_2,
    0,
};
#elif defined(__x86_64__)
extern char profmap_export_anchor_0 __asm__("DllMain");
extern char profmap_export_anchor_1 __asm__("RemapAndMoveUserA");
extern char profmap_export_anchor_2 __asm__("RemapAndMoveUserW");
__attribute__((used)) static const void *const profmap_export_anchors[] = {
    &profmap_export_anchor_0,
    &profmap_export_anchor_1,
    &profmap_export_anchor_2,
    0,
};
#elif defined(__aarch64__)
extern char profmap_export_anchor_0 __asm__("DllMain");
extern char profmap_export_anchor_1 __asm__("RemapAndMoveUserA");
extern char profmap_export_anchor_2 __asm__("RemapAndMoveUserW");
__attribute__((used)) static const void *const profmap_export_anchors[] = {
    &profmap_export_anchor_0,
    &profmap_export_anchor_1,
    &profmap_export_anchor_2,
    0,
};
#endif
