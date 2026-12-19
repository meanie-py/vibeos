/* pidgen is Rust (sdk/lib/rust/pidgen-rust); a CMake target needs one TU. */
typedef int pidgen_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char pidgen_export_anchor_0 __asm__("_PIDGenSimpA@36");
extern char pidgen_export_anchor_1 __asm__("_PIDGenSimpW@36");
__attribute__((used)) static const void *const pidgen_export_anchors[] = {
    &pidgen_export_anchor_0,
    &pidgen_export_anchor_1,
    0,
};
#elif defined(__x86_64__)
extern char pidgen_export_anchor_0 __asm__("PIDGenSimpA");
extern char pidgen_export_anchor_1 __asm__("PIDGenSimpW");
__attribute__((used)) static const void *const pidgen_export_anchors[] = {
    &pidgen_export_anchor_0,
    &pidgen_export_anchor_1,
    0,
};
#elif defined(__aarch64__)
extern char pidgen_export_anchor_0 __asm__("PIDGenSimpA");
extern char pidgen_export_anchor_1 __asm__("PIDGenSimpW");
__attribute__((used)) static const void *const pidgen_export_anchors[] = {
    &pidgen_export_anchor_0,
    &pidgen_export_anchor_1,
    0,
};
#endif
