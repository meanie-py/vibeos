/* msimg32 is Rust (sdk/lib/rust/msimg32-rust); a CMake target needs one TU. */
typedef int msimg32_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char msimg32_export_anchor_0 __asm__("_DllMain@12");
extern char msimg32_export_anchor_1 __asm__("_vSetDdrawflag@0");
__attribute__((used)) static const void *const msimg32_export_anchors[] = {
    &msimg32_export_anchor_0,
    &msimg32_export_anchor_1,
    0,
};
#elif defined(__x86_64__)
extern char msimg32_export_anchor_0 __asm__("DllMain");
extern char msimg32_export_anchor_1 __asm__("vSetDdrawflag");
__attribute__((used)) static const void *const msimg32_export_anchors[] = {
    &msimg32_export_anchor_0,
    &msimg32_export_anchor_1,
    0,
};
#elif defined(__aarch64__)
extern char msimg32_export_anchor_0 __asm__("DllMain");
extern char msimg32_export_anchor_1 __asm__("vSetDdrawflag");
__attribute__((used)) static const void *const msimg32_export_anchors[] = {
    &msimg32_export_anchor_0,
    &msimg32_export_anchor_1,
    0,
};
#endif
