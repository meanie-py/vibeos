/* mshtml is Rust (sdk/lib/rust/mshtml-rust); a CMake target needs one TU. */
typedef int mshtml_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char mshtml_export_anchor_0 __asm__("_DllCanUnloadNow@0");
extern char mshtml_export_anchor_1 __asm__("_DllGetClassObject@12");
extern char mshtml_export_anchor_2 __asm__("_DllInstall@8");
extern char mshtml_export_anchor_3 __asm__("_DllRegisterServer@0");
extern char mshtml_export_anchor_4 __asm__("_DllUnregisterServer@0");
extern char mshtml_export_anchor_5 __asm__("_NP_GetEntryPoints@4");
extern char mshtml_export_anchor_6 __asm__("_PrintHTML@16");
extern char mshtml_export_anchor_7 __asm__("_RNIGetCompatibleVersion@0");
extern char mshtml_export_anchor_8 __asm__("_RunHTMLApplication@16");
extern char mshtml_export_anchor_9 __asm__("_ShowHTMLDialog@20");
__attribute__((used)) static const void *const mshtml_export_anchors[] = {
    &mshtml_export_anchor_0,
    &mshtml_export_anchor_1,
    &mshtml_export_anchor_2,
    &mshtml_export_anchor_3,
    &mshtml_export_anchor_4,
    &mshtml_export_anchor_5,
    &mshtml_export_anchor_6,
    &mshtml_export_anchor_7,
    &mshtml_export_anchor_8,
    &mshtml_export_anchor_9,
    0,
};
#elif defined(__x86_64__)
extern char mshtml_export_anchor_0 __asm__("DllCanUnloadNow");
extern char mshtml_export_anchor_1 __asm__("DllGetClassObject");
extern char mshtml_export_anchor_2 __asm__("DllInstall");
extern char mshtml_export_anchor_3 __asm__("DllRegisterServer");
extern char mshtml_export_anchor_4 __asm__("DllUnregisterServer");
extern char mshtml_export_anchor_5 __asm__("NP_GetEntryPoints");
extern char mshtml_export_anchor_6 __asm__("PrintHTML");
extern char mshtml_export_anchor_7 __asm__("RNIGetCompatibleVersion");
extern char mshtml_export_anchor_8 __asm__("RunHTMLApplication");
extern char mshtml_export_anchor_9 __asm__("ShowHTMLDialog");
__attribute__((used)) static const void *const mshtml_export_anchors[] = {
    &mshtml_export_anchor_0,
    &mshtml_export_anchor_1,
    &mshtml_export_anchor_2,
    &mshtml_export_anchor_3,
    &mshtml_export_anchor_4,
    &mshtml_export_anchor_5,
    &mshtml_export_anchor_6,
    &mshtml_export_anchor_7,
    &mshtml_export_anchor_8,
    &mshtml_export_anchor_9,
    0,
};
#elif defined(__aarch64__)
extern char mshtml_export_anchor_0 __asm__("DllCanUnloadNow");
extern char mshtml_export_anchor_1 __asm__("DllGetClassObject");
extern char mshtml_export_anchor_2 __asm__("DllInstall");
extern char mshtml_export_anchor_3 __asm__("DllRegisterServer");
extern char mshtml_export_anchor_4 __asm__("DllUnregisterServer");
extern char mshtml_export_anchor_5 __asm__("NP_GetEntryPoints");
extern char mshtml_export_anchor_6 __asm__("PrintHTML");
extern char mshtml_export_anchor_7 __asm__("RNIGetCompatibleVersion");
extern char mshtml_export_anchor_8 __asm__("RunHTMLApplication");
extern char mshtml_export_anchor_9 __asm__("ShowHTMLDialog");
__attribute__((used)) static const void *const mshtml_export_anchors[] = {
    &mshtml_export_anchor_0,
    &mshtml_export_anchor_1,
    &mshtml_export_anchor_2,
    &mshtml_export_anchor_3,
    &mshtml_export_anchor_4,
    &mshtml_export_anchor_5,
    &mshtml_export_anchor_6,
    &mshtml_export_anchor_7,
    &mshtml_export_anchor_8,
    &mshtml_export_anchor_9,
    0,
};
#endif
