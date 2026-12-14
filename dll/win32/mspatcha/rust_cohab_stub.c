/* mspatcha is Rust (sdk/lib/rust/mspatcha-rust); a CMake target needs one TU. */
typedef int mspatcha_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char mspatcha_export_anchor_0 __asm__("_ApplyPatchToFileA@16");
extern char mspatcha_export_anchor_1 __asm__("_ApplyPatchToFileByHandles@16");
extern char mspatcha_export_anchor_2 __asm__("_ApplyPatchToFileW@16");
extern char mspatcha_export_anchor_3 __asm__("_GetFilePatchSignatureA@36");
extern char mspatcha_export_anchor_4 __asm__("_GetFilePatchSignatureByHandle@36");
extern char mspatcha_export_anchor_5 __asm__("_GetFilePatchSignatureW@36");
extern char mspatcha_export_anchor_6 __asm__("_TestApplyPatchToFileA@12");
extern char mspatcha_export_anchor_7 __asm__("_TestApplyPatchToFileByHandles@12");
extern char mspatcha_export_anchor_8 __asm__("_TestApplyPatchToFileW@12");
__attribute__((used)) static const void *const mspatcha_export_anchors[] = {
    &mspatcha_export_anchor_0,
    &mspatcha_export_anchor_1,
    &mspatcha_export_anchor_2,
    &mspatcha_export_anchor_3,
    &mspatcha_export_anchor_4,
    &mspatcha_export_anchor_5,
    &mspatcha_export_anchor_6,
    &mspatcha_export_anchor_7,
    &mspatcha_export_anchor_8,
    0,
};
#elif defined(__x86_64__)
extern char mspatcha_export_anchor_0 __asm__("ApplyPatchToFileA");
extern char mspatcha_export_anchor_1 __asm__("ApplyPatchToFileByHandles");
extern char mspatcha_export_anchor_2 __asm__("ApplyPatchToFileW");
extern char mspatcha_export_anchor_3 __asm__("GetFilePatchSignatureA");
extern char mspatcha_export_anchor_4 __asm__("GetFilePatchSignatureByHandle");
extern char mspatcha_export_anchor_5 __asm__("GetFilePatchSignatureW");
extern char mspatcha_export_anchor_6 __asm__("TestApplyPatchToFileA");
extern char mspatcha_export_anchor_7 __asm__("TestApplyPatchToFileByHandles");
extern char mspatcha_export_anchor_8 __asm__("TestApplyPatchToFileW");
__attribute__((used)) static const void *const mspatcha_export_anchors[] = {
    &mspatcha_export_anchor_0,
    &mspatcha_export_anchor_1,
    &mspatcha_export_anchor_2,
    &mspatcha_export_anchor_3,
    &mspatcha_export_anchor_4,
    &mspatcha_export_anchor_5,
    &mspatcha_export_anchor_6,
    &mspatcha_export_anchor_7,
    &mspatcha_export_anchor_8,
    0,
};
#elif defined(__aarch64__)
extern char mspatcha_export_anchor_0 __asm__("ApplyPatchToFileA");
extern char mspatcha_export_anchor_1 __asm__("ApplyPatchToFileByHandles");
extern char mspatcha_export_anchor_2 __asm__("ApplyPatchToFileW");
extern char mspatcha_export_anchor_3 __asm__("GetFilePatchSignatureA");
extern char mspatcha_export_anchor_4 __asm__("GetFilePatchSignatureByHandle");
extern char mspatcha_export_anchor_5 __asm__("GetFilePatchSignatureW");
extern char mspatcha_export_anchor_6 __asm__("TestApplyPatchToFileA");
extern char mspatcha_export_anchor_7 __asm__("TestApplyPatchToFileByHandles");
extern char mspatcha_export_anchor_8 __asm__("TestApplyPatchToFileW");
__attribute__((used)) static const void *const mspatcha_export_anchors[] = {
    &mspatcha_export_anchor_0,
    &mspatcha_export_anchor_1,
    &mspatcha_export_anchor_2,
    &mspatcha_export_anchor_3,
    &mspatcha_export_anchor_4,
    &mspatcha_export_anchor_5,
    &mspatcha_export_anchor_6,
    &mspatcha_export_anchor_7,
    &mspatcha_export_anchor_8,
    0,
};
#endif
