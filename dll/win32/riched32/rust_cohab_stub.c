/* riched32 is Rust (sdk/lib/rust/riched32-rust); a CMake target needs one TU. */
typedef int riched32_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char riched32_export_anchor_0 __asm__("_DllGetVersion@4");
__attribute__((used)) static const void *const riched32_export_anchors[] = {
    &riched32_export_anchor_0,
    0,
};
#elif defined(__x86_64__)
extern char riched32_export_anchor_0 __asm__("DllGetVersion");
__attribute__((used)) static const void *const riched32_export_anchors[] = {
    &riched32_export_anchor_0,
    0,
};
#elif defined(__aarch64__)
extern char riched32_export_anchor_0 __asm__("DllGetVersion");
__attribute__((used)) static const void *const riched32_export_anchors[] = {
    &riched32_export_anchor_0,
    0,
};
#endif
