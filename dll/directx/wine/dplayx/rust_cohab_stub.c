/* dplayx is Rust (sdk/lib/rust/dplayx-rust); a CMake target needs one TU. */
typedef int dplayx_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char dplayx_export_anchor_0 __asm__("_DirectPlayCreate@12");
extern char dplayx_export_anchor_1 __asm__("_DirectPlayEnumerateA@8");
extern char dplayx_export_anchor_2 __asm__("_DirectPlayEnumerateW@8");
extern char dplayx_export_anchor_3 __asm__("_DirectPlayLobbyCreateA@20");
extern char dplayx_export_anchor_4 __asm__("_DirectPlayLobbyCreateW@20");
extern char dplayx_export_anchor_5 __asm__("_DllCanUnloadNow@0");
extern char dplayx_export_anchor_6 __asm__("_DllGetClassObject@12");
extern char dplayx_export_anchor_7 __asm__("_DllRegisterServer@0");
extern char dplayx_export_anchor_8 __asm__("_DllUnregisterServer@0");
__attribute__((used)) static const void *const dplayx_export_anchors[] = {
    &dplayx_export_anchor_0,
    &dplayx_export_anchor_1,
    &dplayx_export_anchor_2,
    &dplayx_export_anchor_3,
    &dplayx_export_anchor_4,
    &dplayx_export_anchor_5,
    &dplayx_export_anchor_6,
    &dplayx_export_anchor_7,
    &dplayx_export_anchor_8,
    0,
};
#elif defined(__x86_64__)
extern char dplayx_export_anchor_0 __asm__("DirectPlayCreate");
extern char dplayx_export_anchor_1 __asm__("DirectPlayEnumerateA");
extern char dplayx_export_anchor_2 __asm__("DirectPlayEnumerateW");
extern char dplayx_export_anchor_3 __asm__("DirectPlayLobbyCreateA");
extern char dplayx_export_anchor_4 __asm__("DirectPlayLobbyCreateW");
extern char dplayx_export_anchor_5 __asm__("DllCanUnloadNow");
extern char dplayx_export_anchor_6 __asm__("DllGetClassObject");
extern char dplayx_export_anchor_7 __asm__("DllRegisterServer");
extern char dplayx_export_anchor_8 __asm__("DllUnregisterServer");
__attribute__((used)) static const void *const dplayx_export_anchors[] = {
    &dplayx_export_anchor_0,
    &dplayx_export_anchor_1,
    &dplayx_export_anchor_2,
    &dplayx_export_anchor_3,
    &dplayx_export_anchor_4,
    &dplayx_export_anchor_5,
    &dplayx_export_anchor_6,
    &dplayx_export_anchor_7,
    &dplayx_export_anchor_8,
    0,
};
#elif defined(__aarch64__)
extern char dplayx_export_anchor_0 __asm__("DirectPlayCreate");
extern char dplayx_export_anchor_1 __asm__("DirectPlayEnumerateA");
extern char dplayx_export_anchor_2 __asm__("DirectPlayEnumerateW");
extern char dplayx_export_anchor_3 __asm__("DirectPlayLobbyCreateA");
extern char dplayx_export_anchor_4 __asm__("DirectPlayLobbyCreateW");
extern char dplayx_export_anchor_5 __asm__("DllCanUnloadNow");
extern char dplayx_export_anchor_6 __asm__("DllGetClassObject");
extern char dplayx_export_anchor_7 __asm__("DllRegisterServer");
extern char dplayx_export_anchor_8 __asm__("DllUnregisterServer");
__attribute__((used)) static const void *const dplayx_export_anchors[] = {
    &dplayx_export_anchor_0,
    &dplayx_export_anchor_1,
    &dplayx_export_anchor_2,
    &dplayx_export_anchor_3,
    &dplayx_export_anchor_4,
    &dplayx_export_anchor_5,
    &dplayx_export_anchor_6,
    &dplayx_export_anchor_7,
    &dplayx_export_anchor_8,
    0,
};
#endif
