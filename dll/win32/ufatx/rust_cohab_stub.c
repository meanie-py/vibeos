/* ufatx is Rust (sdk/lib/rust/ufatx-rust); a CMake target needs one TU. */
typedef int ufatx_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char ufatx_export_anchor_0 __asm__("_VfatxChkdsk@44");
extern char ufatx_export_anchor_1 __asm__("_VfatxFormat@28");
__attribute__((used)) static const void *const ufatx_export_anchors[] = {
    &ufatx_export_anchor_0,
    &ufatx_export_anchor_1,
    0,
};
#elif defined(__x86_64__)
extern char ufatx_export_anchor_0 __asm__("VfatxChkdsk");
extern char ufatx_export_anchor_1 __asm__("VfatxFormat");
__attribute__((used)) static const void *const ufatx_export_anchors[] = {
    &ufatx_export_anchor_0,
    &ufatx_export_anchor_1,
    0,
};
#elif defined(__aarch64__)
extern char ufatx_export_anchor_0 __asm__("VfatxChkdsk");
extern char ufatx_export_anchor_1 __asm__("VfatxFormat");
__attribute__((used)) static const void *const ufatx_export_anchors[] = {
    &ufatx_export_anchor_0,
    &ufatx_export_anchor_1,
    0,
};
#endif
