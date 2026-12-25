/* bcryptprimitives is Rust (sdk/lib/rust/bcryptprimitives-rust); a CMake target needs one TU. */
typedef int bcryptprimitives_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char bcryptprimitives_export_anchor_0 __asm__("_ProcessPrng@8");
__attribute__((used)) static const void *const bcryptprimitives_export_anchors[] = {
    &bcryptprimitives_export_anchor_0,
    0,
};
#elif defined(__x86_64__)
extern char bcryptprimitives_export_anchor_0 __asm__("ProcessPrng");
__attribute__((used)) static const void *const bcryptprimitives_export_anchors[] = {
    &bcryptprimitives_export_anchor_0,
    0,
};
#elif defined(__aarch64__)
extern char bcryptprimitives_export_anchor_0 __asm__("ProcessPrng");
__attribute__((used)) static const void *const bcryptprimitives_export_anchors[] = {
    &bcryptprimitives_export_anchor_0,
    0,
};
#endif
