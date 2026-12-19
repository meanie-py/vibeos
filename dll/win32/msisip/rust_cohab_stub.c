/* msisip is Rust (sdk/lib/rust/msisip-rust); a CMake target needs one TU. */
typedef int msisip_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char msisip_export_anchor_0 __asm__("_DllRegisterServer@0");
extern char msisip_export_anchor_1 __asm__("_DllUnregisterServer@0");
extern char msisip_export_anchor_2 __asm__("_MsiSIPGetSignedDataMsg@20");
extern char msisip_export_anchor_3 __asm__("_MsiSIPIsMyTypeOfFile@8");
__attribute__((used)) static const void *const msisip_export_anchors[] = {
    &msisip_export_anchor_0,
    &msisip_export_anchor_1,
    &msisip_export_anchor_2,
    &msisip_export_anchor_3,
    0,
};
#elif defined(__x86_64__)
extern char msisip_export_anchor_0 __asm__("DllRegisterServer");
extern char msisip_export_anchor_1 __asm__("DllUnregisterServer");
extern char msisip_export_anchor_2 __asm__("MsiSIPGetSignedDataMsg");
extern char msisip_export_anchor_3 __asm__("MsiSIPIsMyTypeOfFile");
__attribute__((used)) static const void *const msisip_export_anchors[] = {
    &msisip_export_anchor_0,
    &msisip_export_anchor_1,
    &msisip_export_anchor_2,
    &msisip_export_anchor_3,
    0,
};
#elif defined(__aarch64__)
extern char msisip_export_anchor_0 __asm__("DllRegisterServer");
extern char msisip_export_anchor_1 __asm__("DllUnregisterServer");
extern char msisip_export_anchor_2 __asm__("MsiSIPGetSignedDataMsg");
extern char msisip_export_anchor_3 __asm__("MsiSIPIsMyTypeOfFile");
__attribute__((used)) static const void *const msisip_export_anchors[] = {
    &msisip_export_anchor_0,
    &msisip_export_anchor_1,
    &msisip_export_anchor_2,
    &msisip_export_anchor_3,
    0,
};
#endif
