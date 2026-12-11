/* rshell is Rust (sdk/lib/rust/rshell-rust); a CMake target needs one TU. */
typedef int rshell_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char rshell_export_anchor_0 __asm__("_DllCanUnloadNow@0");
extern char rshell_export_anchor_1 __asm__("_DllGetClassObject@12");
extern char rshell_export_anchor_2 __asm__("_DllRegisterServer@0");
extern char rshell_export_anchor_3 __asm__("_DllUnregisterServer@0");
extern char rshell_export_anchor_4 __asm__("_RSHELL_CBandSiteMenu_CreateInstance@8");
extern char rshell_export_anchor_5 __asm__("_RSHELL_CBandSite_CreateInstance@12");
extern char rshell_export_anchor_6 __asm__("_RSHELL_CMenuBand_CreateInstance@8");
extern char rshell_export_anchor_7 __asm__("_RSHELL_CMenuDeskBar_CreateInstance@8");
extern char rshell_export_anchor_8 __asm__("_RSHELL_CMenuSite_CreateInstance@8");
extern char rshell_export_anchor_9 __asm__("_RSHELL_CMergedFolder_CreateInstance@8");
extern char rshell_export_anchor_10 __asm__("_RSHELL_CStartMenu_CreateInstance@8");
__attribute__((used)) static const void *const rshell_export_anchors[] = {
    &rshell_export_anchor_0,
    &rshell_export_anchor_1,
    &rshell_export_anchor_2,
    &rshell_export_anchor_3,
    &rshell_export_anchor_4,
    &rshell_export_anchor_5,
    &rshell_export_anchor_6,
    &rshell_export_anchor_7,
    &rshell_export_anchor_8,
    &rshell_export_anchor_9,
    &rshell_export_anchor_10,
    0,
};
#elif defined(__x86_64__)
extern char rshell_export_anchor_0 __asm__("DllCanUnloadNow");
extern char rshell_export_anchor_1 __asm__("DllGetClassObject");
extern char rshell_export_anchor_2 __asm__("DllRegisterServer");
extern char rshell_export_anchor_3 __asm__("DllUnregisterServer");
extern char rshell_export_anchor_4 __asm__("RSHELL_CBandSiteMenu_CreateInstance");
extern char rshell_export_anchor_5 __asm__("RSHELL_CBandSite_CreateInstance");
extern char rshell_export_anchor_6 __asm__("RSHELL_CMenuBand_CreateInstance");
extern char rshell_export_anchor_7 __asm__("RSHELL_CMenuDeskBar_CreateInstance");
extern char rshell_export_anchor_8 __asm__("RSHELL_CMenuSite_CreateInstance");
extern char rshell_export_anchor_9 __asm__("RSHELL_CMergedFolder_CreateInstance");
extern char rshell_export_anchor_10 __asm__("RSHELL_CStartMenu_CreateInstance");
__attribute__((used)) static const void *const rshell_export_anchors[] = {
    &rshell_export_anchor_0,
    &rshell_export_anchor_1,
    &rshell_export_anchor_2,
    &rshell_export_anchor_3,
    &rshell_export_anchor_4,
    &rshell_export_anchor_5,
    &rshell_export_anchor_6,
    &rshell_export_anchor_7,
    &rshell_export_anchor_8,
    &rshell_export_anchor_9,
    &rshell_export_anchor_10,
    0,
};
#elif defined(__aarch64__)
extern char rshell_export_anchor_0 __asm__("DllCanUnloadNow");
extern char rshell_export_anchor_1 __asm__("DllGetClassObject");
extern char rshell_export_anchor_2 __asm__("DllRegisterServer");
extern char rshell_export_anchor_3 __asm__("DllUnregisterServer");
extern char rshell_export_anchor_4 __asm__("RSHELL_CBandSiteMenu_CreateInstance");
extern char rshell_export_anchor_5 __asm__("RSHELL_CBandSite_CreateInstance");
extern char rshell_export_anchor_6 __asm__("RSHELL_CMenuBand_CreateInstance");
extern char rshell_export_anchor_7 __asm__("RSHELL_CMenuDeskBar_CreateInstance");
extern char rshell_export_anchor_8 __asm__("RSHELL_CMenuSite_CreateInstance");
extern char rshell_export_anchor_9 __asm__("RSHELL_CMergedFolder_CreateInstance");
extern char rshell_export_anchor_10 __asm__("RSHELL_CStartMenu_CreateInstance");
__attribute__((used)) static const void *const rshell_export_anchors[] = {
    &rshell_export_anchor_0,
    &rshell_export_anchor_1,
    &rshell_export_anchor_2,
    &rshell_export_anchor_3,
    &rshell_export_anchor_4,
    &rshell_export_anchor_5,
    &rshell_export_anchor_6,
    &rshell_export_anchor_7,
    &rshell_export_anchor_8,
    &rshell_export_anchor_9,
    &rshell_export_anchor_10,
    0,
};
#endif
