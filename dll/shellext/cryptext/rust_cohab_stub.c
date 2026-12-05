/* cryptext is Rust (sdk/lib/rust/cryptext-rust); a CMake target needs one TU. */
typedef int cryptext_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char cryptext_export_anchor_0 __asm__("_CryptExtOpenCER@16");
extern char cryptext_export_anchor_1 __asm__("_CryptExtOpenCERW@16");
__attribute__((used)) static const void *const cryptext_export_anchors[] = {
    &cryptext_export_anchor_0,
    &cryptext_export_anchor_1,
    0,
};
#elif defined(__x86_64__)
extern char cryptext_export_anchor_0 __asm__("CryptExtOpenCER");
extern char cryptext_export_anchor_1 __asm__("CryptExtOpenCERW");
__attribute__((used)) static const void *const cryptext_export_anchors[] = {
    &cryptext_export_anchor_0,
    &cryptext_export_anchor_1,
    0,
};
#elif defined(__aarch64__)
extern char cryptext_export_anchor_0 __asm__("CryptExtOpenCER");
extern char cryptext_export_anchor_1 __asm__("CryptExtOpenCERW");
__attribute__((used)) static const void *const cryptext_export_anchors[] = {
    &cryptext_export_anchor_0,
    &cryptext_export_anchor_1,
    0,
};
#endif
