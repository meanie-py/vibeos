/* dbgeng is Rust (sdk/lib/rust/dbgeng-rust); a CMake target needs one TU. */
typedef int dbgeng_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char dbgeng_export_anchor_0 __asm__("_DebugConnect@12");
extern char dbgeng_export_anchor_1 __asm__("_DebugCreate@8");
extern char dbgeng_export_anchor_2 __asm__("_DebugCreateEx@12");
extern char dbgeng_export_anchor_3 __asm__("_DebugExtensionInitialize@8");
__attribute__((used)) static const void *const dbgeng_export_anchors[] = {
    &dbgeng_export_anchor_0,
    &dbgeng_export_anchor_1,
    &dbgeng_export_anchor_2,
    &dbgeng_export_anchor_3,
    0,
};
#elif defined(__x86_64__)
extern char dbgeng_export_anchor_0 __asm__("DebugConnect");
extern char dbgeng_export_anchor_1 __asm__("DebugCreate");
extern char dbgeng_export_anchor_2 __asm__("DebugCreateEx");
extern char dbgeng_export_anchor_3 __asm__("DebugExtensionInitialize");
__attribute__((used)) static const void *const dbgeng_export_anchors[] = {
    &dbgeng_export_anchor_0,
    &dbgeng_export_anchor_1,
    &dbgeng_export_anchor_2,
    &dbgeng_export_anchor_3,
    0,
};
#elif defined(__aarch64__)
extern char dbgeng_export_anchor_0 __asm__("DebugConnect");
extern char dbgeng_export_anchor_1 __asm__("DebugCreate");
extern char dbgeng_export_anchor_2 __asm__("DebugCreateEx");
extern char dbgeng_export_anchor_3 __asm__("DebugExtensionInitialize");
__attribute__((used)) static const void *const dbgeng_export_anchors[] = {
    &dbgeng_export_anchor_0,
    &dbgeng_export_anchor_1,
    &dbgeng_export_anchor_2,
    &dbgeng_export_anchor_3,
    0,
};
#endif
