/* cryptui is Rust (sdk/lib/rust/cryptui-rust); a CMake target needs one TU. */
typedef int cryptui_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char cryptui_export_anchor_0 __asm__("_CryptUIDlgCertMgr@4");
extern char cryptui_export_anchor_1 __asm__("_CryptUIDlgSelectCertificateA@4");
extern char cryptui_export_anchor_2 __asm__("_CryptUIDlgSelectCertificateFromStore@28");
extern char cryptui_export_anchor_3 __asm__("_CryptUIDlgSelectCertificateW@4");
extern char cryptui_export_anchor_4 __asm__("_CryptUIDlgSelectStoreA@4");
extern char cryptui_export_anchor_5 __asm__("_CryptUIDlgSelectStoreW@4");
extern char cryptui_export_anchor_6 __asm__("_CryptUIDlgViewCertificateA@8");
extern char cryptui_export_anchor_7 __asm__("_CryptUIDlgViewCertificateW@8");
extern char cryptui_export_anchor_8 __asm__("_CryptUIDlgViewContext@24");
extern char cryptui_export_anchor_9 __asm__("_CryptUIDlgViewSignerInfoA@4");
extern char cryptui_export_anchor_10 __asm__("_CryptUIWizDigitalSign@20");
extern char cryptui_export_anchor_11 __asm__("_CryptUIWizExport@20");
extern char cryptui_export_anchor_12 __asm__("_CryptUIWizImport@20");
extern char cryptui_export_anchor_13 __asm__("_DllRegisterServer@0");
extern char cryptui_export_anchor_14 __asm__("_DllUnregisterServer@0");
__attribute__((used)) static const void *const cryptui_export_anchors[] = {
    &cryptui_export_anchor_0,
    &cryptui_export_anchor_1,
    &cryptui_export_anchor_2,
    &cryptui_export_anchor_3,
    &cryptui_export_anchor_4,
    &cryptui_export_anchor_5,
    &cryptui_export_anchor_6,
    &cryptui_export_anchor_7,
    &cryptui_export_anchor_8,
    &cryptui_export_anchor_9,
    &cryptui_export_anchor_10,
    &cryptui_export_anchor_11,
    &cryptui_export_anchor_12,
    &cryptui_export_anchor_13,
    &cryptui_export_anchor_14,
    0,
};
#elif defined(__x86_64__)
extern char cryptui_export_anchor_0 __asm__("CryptUIDlgCertMgr");
extern char cryptui_export_anchor_1 __asm__("CryptUIDlgSelectCertificateA");
extern char cryptui_export_anchor_2 __asm__("CryptUIDlgSelectCertificateFromStore");
extern char cryptui_export_anchor_3 __asm__("CryptUIDlgSelectCertificateW");
extern char cryptui_export_anchor_4 __asm__("CryptUIDlgSelectStoreA");
extern char cryptui_export_anchor_5 __asm__("CryptUIDlgSelectStoreW");
extern char cryptui_export_anchor_6 __asm__("CryptUIDlgViewCertificateA");
extern char cryptui_export_anchor_7 __asm__("CryptUIDlgViewCertificateW");
extern char cryptui_export_anchor_8 __asm__("CryptUIDlgViewContext");
extern char cryptui_export_anchor_9 __asm__("CryptUIDlgViewSignerInfoA");
extern char cryptui_export_anchor_10 __asm__("CryptUIWizDigitalSign");
extern char cryptui_export_anchor_11 __asm__("CryptUIWizExport");
extern char cryptui_export_anchor_12 __asm__("CryptUIWizImport");
extern char cryptui_export_anchor_13 __asm__("DllRegisterServer");
extern char cryptui_export_anchor_14 __asm__("DllUnregisterServer");
__attribute__((used)) static const void *const cryptui_export_anchors[] = {
    &cryptui_export_anchor_0,
    &cryptui_export_anchor_1,
    &cryptui_export_anchor_2,
    &cryptui_export_anchor_3,
    &cryptui_export_anchor_4,
    &cryptui_export_anchor_5,
    &cryptui_export_anchor_6,
    &cryptui_export_anchor_7,
    &cryptui_export_anchor_8,
    &cryptui_export_anchor_9,
    &cryptui_export_anchor_10,
    &cryptui_export_anchor_11,
    &cryptui_export_anchor_12,
    &cryptui_export_anchor_13,
    &cryptui_export_anchor_14,
    0,
};
#elif defined(__aarch64__)
extern char cryptui_export_anchor_0 __asm__("CryptUIDlgCertMgr");
extern char cryptui_export_anchor_1 __asm__("CryptUIDlgSelectCertificateA");
extern char cryptui_export_anchor_2 __asm__("CryptUIDlgSelectCertificateFromStore");
extern char cryptui_export_anchor_3 __asm__("CryptUIDlgSelectCertificateW");
extern char cryptui_export_anchor_4 __asm__("CryptUIDlgSelectStoreA");
extern char cryptui_export_anchor_5 __asm__("CryptUIDlgSelectStoreW");
extern char cryptui_export_anchor_6 __asm__("CryptUIDlgViewCertificateA");
extern char cryptui_export_anchor_7 __asm__("CryptUIDlgViewCertificateW");
extern char cryptui_export_anchor_8 __asm__("CryptUIDlgViewContext");
extern char cryptui_export_anchor_9 __asm__("CryptUIDlgViewSignerInfoA");
extern char cryptui_export_anchor_10 __asm__("CryptUIWizDigitalSign");
extern char cryptui_export_anchor_11 __asm__("CryptUIWizExport");
extern char cryptui_export_anchor_12 __asm__("CryptUIWizImport");
extern char cryptui_export_anchor_13 __asm__("DllRegisterServer");
extern char cryptui_export_anchor_14 __asm__("DllUnregisterServer");
__attribute__((used)) static const void *const cryptui_export_anchors[] = {
    &cryptui_export_anchor_0,
    &cryptui_export_anchor_1,
    &cryptui_export_anchor_2,
    &cryptui_export_anchor_3,
    &cryptui_export_anchor_4,
    &cryptui_export_anchor_5,
    &cryptui_export_anchor_6,
    &cryptui_export_anchor_7,
    &cryptui_export_anchor_8,
    &cryptui_export_anchor_9,
    &cryptui_export_anchor_10,
    &cryptui_export_anchor_11,
    &cryptui_export_anchor_12,
    &cryptui_export_anchor_13,
    &cryptui_export_anchor_14,
    0,
};
#endif
