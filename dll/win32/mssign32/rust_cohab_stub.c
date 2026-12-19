/* mssign32 is Rust (sdk/lib/rust/mssign32-rust); a CMake target needs one TU. */
typedef int mssign32_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char mssign32_export_anchor_0 __asm__("_DllRegisterServer@0");
extern char mssign32_export_anchor_1 __asm__("_DllUnregisterServer@0");
extern char mssign32_export_anchor_2 __asm__("_PvkFreeCryptProv@16");
extern char mssign32_export_anchor_3 __asm__("_PvkGetCryptProv@36");
extern char mssign32_export_anchor_4 __asm__("_PvkPrivateKeyAcquireContextFromMemory@36");
extern char mssign32_export_anchor_5 __asm__("_SignerFreeSignerContext@4");
extern char mssign32_export_anchor_6 __asm__("_SignerSign@28");
extern char mssign32_export_anchor_7 __asm__("_SignerSignEx@36");
__attribute__((used)) static const void *const mssign32_export_anchors[] = {
    &mssign32_export_anchor_0,
    &mssign32_export_anchor_1,
    &mssign32_export_anchor_2,
    &mssign32_export_anchor_3,
    &mssign32_export_anchor_4,
    &mssign32_export_anchor_5,
    &mssign32_export_anchor_6,
    &mssign32_export_anchor_7,
    0,
};
#elif defined(__x86_64__)
extern char mssign32_export_anchor_0 __asm__("DllRegisterServer");
extern char mssign32_export_anchor_1 __asm__("DllUnregisterServer");
extern char mssign32_export_anchor_2 __asm__("PvkFreeCryptProv");
extern char mssign32_export_anchor_3 __asm__("PvkGetCryptProv");
extern char mssign32_export_anchor_4 __asm__("PvkPrivateKeyAcquireContextFromMemory");
extern char mssign32_export_anchor_5 __asm__("SignerFreeSignerContext");
extern char mssign32_export_anchor_6 __asm__("SignerSign");
extern char mssign32_export_anchor_7 __asm__("SignerSignEx");
__attribute__((used)) static const void *const mssign32_export_anchors[] = {
    &mssign32_export_anchor_0,
    &mssign32_export_anchor_1,
    &mssign32_export_anchor_2,
    &mssign32_export_anchor_3,
    &mssign32_export_anchor_4,
    &mssign32_export_anchor_5,
    &mssign32_export_anchor_6,
    &mssign32_export_anchor_7,
    0,
};
#elif defined(__aarch64__)
extern char mssign32_export_anchor_0 __asm__("DllRegisterServer");
extern char mssign32_export_anchor_1 __asm__("DllUnregisterServer");
extern char mssign32_export_anchor_2 __asm__("PvkFreeCryptProv");
extern char mssign32_export_anchor_3 __asm__("PvkGetCryptProv");
extern char mssign32_export_anchor_4 __asm__("PvkPrivateKeyAcquireContextFromMemory");
extern char mssign32_export_anchor_5 __asm__("SignerFreeSignerContext");
extern char mssign32_export_anchor_6 __asm__("SignerSign");
extern char mssign32_export_anchor_7 __asm__("SignerSignEx");
__attribute__((used)) static const void *const mssign32_export_anchors[] = {
    &mssign32_export_anchor_0,
    &mssign32_export_anchor_1,
    &mssign32_export_anchor_2,
    &mssign32_export_anchor_3,
    &mssign32_export_anchor_4,
    &mssign32_export_anchor_5,
    &mssign32_export_anchor_6,
    &mssign32_export_anchor_7,
    0,
};
#endif
