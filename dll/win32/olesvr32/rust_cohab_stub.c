/* olesvr32 is Rust (sdk/lib/rust/olesvr32-rust); a CMake target needs one TU. */
typedef int olesvr32_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char olesvr32_export_anchor_0 __asm__("_OleBlockServer@4");
extern char olesvr32_export_anchor_1 __asm__("_OleRegisterServer@20");
extern char olesvr32_export_anchor_2 __asm__("_OleRegisterServerDoc@16");
extern char olesvr32_export_anchor_3 __asm__("_OleRenameServerDoc@8");
extern char olesvr32_export_anchor_4 __asm__("_OleRevertServerDoc@4");
extern char olesvr32_export_anchor_5 __asm__("_OleRevokeServer@4");
extern char olesvr32_export_anchor_6 __asm__("_OleRevokeServerDoc@4");
extern char olesvr32_export_anchor_7 __asm__("_OleSavedServerDoc@4");
extern char olesvr32_export_anchor_8 __asm__("_OleUnblockServer@8");
__attribute__((used)) static const void *const olesvr32_export_anchors[] = {
    &olesvr32_export_anchor_0,
    &olesvr32_export_anchor_1,
    &olesvr32_export_anchor_2,
    &olesvr32_export_anchor_3,
    &olesvr32_export_anchor_4,
    &olesvr32_export_anchor_5,
    &olesvr32_export_anchor_6,
    &olesvr32_export_anchor_7,
    &olesvr32_export_anchor_8,
    0,
};
#elif defined(__x86_64__)
extern char olesvr32_export_anchor_0 __asm__("OleBlockServer");
extern char olesvr32_export_anchor_1 __asm__("OleRegisterServer");
extern char olesvr32_export_anchor_2 __asm__("OleRegisterServerDoc");
extern char olesvr32_export_anchor_3 __asm__("OleRenameServerDoc");
extern char olesvr32_export_anchor_4 __asm__("OleRevertServerDoc");
extern char olesvr32_export_anchor_5 __asm__("OleRevokeServer");
extern char olesvr32_export_anchor_6 __asm__("OleRevokeServerDoc");
extern char olesvr32_export_anchor_7 __asm__("OleSavedServerDoc");
extern char olesvr32_export_anchor_8 __asm__("OleUnblockServer");
__attribute__((used)) static const void *const olesvr32_export_anchors[] = {
    &olesvr32_export_anchor_0,
    &olesvr32_export_anchor_1,
    &olesvr32_export_anchor_2,
    &olesvr32_export_anchor_3,
    &olesvr32_export_anchor_4,
    &olesvr32_export_anchor_5,
    &olesvr32_export_anchor_6,
    &olesvr32_export_anchor_7,
    &olesvr32_export_anchor_8,
    0,
};
#elif defined(__aarch64__)
extern char olesvr32_export_anchor_0 __asm__("OleBlockServer");
extern char olesvr32_export_anchor_1 __asm__("OleRegisterServer");
extern char olesvr32_export_anchor_2 __asm__("OleRegisterServerDoc");
extern char olesvr32_export_anchor_3 __asm__("OleRenameServerDoc");
extern char olesvr32_export_anchor_4 __asm__("OleRevertServerDoc");
extern char olesvr32_export_anchor_5 __asm__("OleRevokeServer");
extern char olesvr32_export_anchor_6 __asm__("OleRevokeServerDoc");
extern char olesvr32_export_anchor_7 __asm__("OleSavedServerDoc");
extern char olesvr32_export_anchor_8 __asm__("OleUnblockServer");
__attribute__((used)) static const void *const olesvr32_export_anchors[] = {
    &olesvr32_export_anchor_0,
    &olesvr32_export_anchor_1,
    &olesvr32_export_anchor_2,
    &olesvr32_export_anchor_3,
    &olesvr32_export_anchor_4,
    &olesvr32_export_anchor_5,
    &olesvr32_export_anchor_6,
    &olesvr32_export_anchor_7,
    &olesvr32_export_anchor_8,
    0,
};
#endif
