/* dinput8 is Rust (sdk/lib/rust/dinput-rust); a CMake target needs one TU. */
typedef int dinput8_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char dinput8_export_anchor_0 __asm__("_DirectInput8Create@20");
extern char dinput8_export_anchor_1 __asm__("_DllCanUnloadNow@0");
extern char dinput8_export_anchor_2 __asm__("_DllGetClassObject@12");
extern char dinput8_export_anchor_3 __asm__("_DllRegisterServer@0");
extern char dinput8_export_anchor_4 __asm__("_DllUnregisterServer@0");
__attribute__((used)) static const void *const dinput8_export_anchors[] = {
    &dinput8_export_anchor_0,
    &dinput8_export_anchor_1,
    &dinput8_export_anchor_2,
    &dinput8_export_anchor_3,
    &dinput8_export_anchor_4,
    0,
};
#elif defined(__x86_64__)
extern char dinput8_export_anchor_0 __asm__("DirectInput8Create");
extern char dinput8_export_anchor_1 __asm__("DllCanUnloadNow");
extern char dinput8_export_anchor_2 __asm__("DllGetClassObject");
extern char dinput8_export_anchor_3 __asm__("DllRegisterServer");
extern char dinput8_export_anchor_4 __asm__("DllUnregisterServer");
__attribute__((used)) static const void *const dinput8_export_anchors[] = {
    &dinput8_export_anchor_0,
    &dinput8_export_anchor_1,
    &dinput8_export_anchor_2,
    &dinput8_export_anchor_3,
    &dinput8_export_anchor_4,
    0,
};
#elif defined(__aarch64__)
extern char dinput8_export_anchor_0 __asm__("DirectInput8Create");
extern char dinput8_export_anchor_1 __asm__("DllCanUnloadNow");
extern char dinput8_export_anchor_2 __asm__("DllGetClassObject");
extern char dinput8_export_anchor_3 __asm__("DllRegisterServer");
extern char dinput8_export_anchor_4 __asm__("DllUnregisterServer");
__attribute__((used)) static const void *const dinput8_export_anchors[] = {
    &dinput8_export_anchor_0,
    &dinput8_export_anchor_1,
    &dinput8_export_anchor_2,
    &dinput8_export_anchor_3,
    &dinput8_export_anchor_4,
    0,
};
#endif
