/* cryptdlg is Rust (sdk/lib/rust/cryptdlg-rust); a CMake target needs one TU. */
typedef int cryptdlg_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char cryptdlg_export_anchor_0 __asm__("_CertTrustCertPolicy@16");
extern char cryptdlg_export_anchor_1 __asm__("_CertTrustCleanup@4");
extern char cryptdlg_export_anchor_2 __asm__("_CertTrustFinalPolicy@4");
extern char cryptdlg_export_anchor_3 __asm__("_CertTrustInit@4");
extern char cryptdlg_export_anchor_4 __asm__("_CertViewPropertiesA@4");
extern char cryptdlg_export_anchor_5 __asm__("_CertViewPropertiesW@4");
extern char cryptdlg_export_anchor_6 __asm__("_DllRegisterServer@0");
extern char cryptdlg_export_anchor_7 __asm__("_DllUnregisterServer@0");
extern char cryptdlg_export_anchor_8 __asm__("_FormatVerisignExtension@36");
extern char cryptdlg_export_anchor_9 __asm__("_GetFriendlyNameOfCertA@12");
extern char cryptdlg_export_anchor_10 __asm__("_GetFriendlyNameOfCertW@12");
__attribute__((used)) static const void *const cryptdlg_export_anchors[] = {
    &cryptdlg_export_anchor_0,
    &cryptdlg_export_anchor_1,
    &cryptdlg_export_anchor_2,
    &cryptdlg_export_anchor_3,
    &cryptdlg_export_anchor_4,
    &cryptdlg_export_anchor_5,
    &cryptdlg_export_anchor_6,
    &cryptdlg_export_anchor_7,
    &cryptdlg_export_anchor_8,
    &cryptdlg_export_anchor_9,
    &cryptdlg_export_anchor_10,
    0,
};
#elif defined(__x86_64__)
extern char cryptdlg_export_anchor_0 __asm__("CertTrustCertPolicy");
extern char cryptdlg_export_anchor_1 __asm__("CertTrustCleanup");
extern char cryptdlg_export_anchor_2 __asm__("CertTrustFinalPolicy");
extern char cryptdlg_export_anchor_3 __asm__("CertTrustInit");
extern char cryptdlg_export_anchor_4 __asm__("CertViewPropertiesA");
extern char cryptdlg_export_anchor_5 __asm__("CertViewPropertiesW");
extern char cryptdlg_export_anchor_6 __asm__("DllRegisterServer");
extern char cryptdlg_export_anchor_7 __asm__("DllUnregisterServer");
extern char cryptdlg_export_anchor_8 __asm__("FormatVerisignExtension");
extern char cryptdlg_export_anchor_9 __asm__("GetFriendlyNameOfCertA");
extern char cryptdlg_export_anchor_10 __asm__("GetFriendlyNameOfCertW");
__attribute__((used)) static const void *const cryptdlg_export_anchors[] = {
    &cryptdlg_export_anchor_0,
    &cryptdlg_export_anchor_1,
    &cryptdlg_export_anchor_2,
    &cryptdlg_export_anchor_3,
    &cryptdlg_export_anchor_4,
    &cryptdlg_export_anchor_5,
    &cryptdlg_export_anchor_6,
    &cryptdlg_export_anchor_7,
    &cryptdlg_export_anchor_8,
    &cryptdlg_export_anchor_9,
    &cryptdlg_export_anchor_10,
    0,
};
#elif defined(__aarch64__)
extern char cryptdlg_export_anchor_0 __asm__("CertTrustCertPolicy");
extern char cryptdlg_export_anchor_1 __asm__("CertTrustCleanup");
extern char cryptdlg_export_anchor_2 __asm__("CertTrustFinalPolicy");
extern char cryptdlg_export_anchor_3 __asm__("CertTrustInit");
extern char cryptdlg_export_anchor_4 __asm__("CertViewPropertiesA");
extern char cryptdlg_export_anchor_5 __asm__("CertViewPropertiesW");
extern char cryptdlg_export_anchor_6 __asm__("DllRegisterServer");
extern char cryptdlg_export_anchor_7 __asm__("DllUnregisterServer");
extern char cryptdlg_export_anchor_8 __asm__("FormatVerisignExtension");
extern char cryptdlg_export_anchor_9 __asm__("GetFriendlyNameOfCertA");
extern char cryptdlg_export_anchor_10 __asm__("GetFriendlyNameOfCertW");
__attribute__((used)) static const void *const cryptdlg_export_anchors[] = {
    &cryptdlg_export_anchor_0,
    &cryptdlg_export_anchor_1,
    &cryptdlg_export_anchor_2,
    &cryptdlg_export_anchor_3,
    &cryptdlg_export_anchor_4,
    &cryptdlg_export_anchor_5,
    &cryptdlg_export_anchor_6,
    &cryptdlg_export_anchor_7,
    &cryptdlg_export_anchor_8,
    &cryptdlg_export_anchor_9,
    &cryptdlg_export_anchor_10,
    0,
};
#endif
