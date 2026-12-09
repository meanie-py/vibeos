/* fusion is Rust (sdk/lib/rust/fusion-rust); a CMake target needs one TU. */
typedef int fusion_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char fusion_export_anchor_0 __asm__("_ClearDownloadCache@0");
extern char fusion_export_anchor_1 __asm__("_CopyPDBs@4");
extern char fusion_export_anchor_2 __asm__("_CreateApplicationContext@8");
extern char fusion_export_anchor_3 __asm__("_CreateAssemblyCache@8");
extern char fusion_export_anchor_4 __asm__("_CreateAssemblyEnum@20");
extern char fusion_export_anchor_5 __asm__("_CreateAssemblyNameObject@16");
extern char fusion_export_anchor_6 __asm__("_CreateInstallReferenceEnum@16");
extern char fusion_export_anchor_7 __asm__("_GetCachePath@12");
extern char fusion_export_anchor_8 __asm__("_InitializeFusion@0");
__attribute__((used)) static const void *const fusion_export_anchors[] = {
    &fusion_export_anchor_0,
    &fusion_export_anchor_1,
    &fusion_export_anchor_2,
    &fusion_export_anchor_3,
    &fusion_export_anchor_4,
    &fusion_export_anchor_5,
    &fusion_export_anchor_6,
    &fusion_export_anchor_7,
    &fusion_export_anchor_8,
    0,
};
#elif defined(__x86_64__)
extern char fusion_export_anchor_0 __asm__("ClearDownloadCache");
extern char fusion_export_anchor_1 __asm__("CopyPDBs");
extern char fusion_export_anchor_2 __asm__("CreateApplicationContext");
extern char fusion_export_anchor_3 __asm__("CreateAssemblyCache");
extern char fusion_export_anchor_4 __asm__("CreateAssemblyEnum");
extern char fusion_export_anchor_5 __asm__("CreateAssemblyNameObject");
extern char fusion_export_anchor_6 __asm__("CreateInstallReferenceEnum");
extern char fusion_export_anchor_7 __asm__("GetCachePath");
extern char fusion_export_anchor_8 __asm__("InitializeFusion");
__attribute__((used)) static const void *const fusion_export_anchors[] = {
    &fusion_export_anchor_0,
    &fusion_export_anchor_1,
    &fusion_export_anchor_2,
    &fusion_export_anchor_3,
    &fusion_export_anchor_4,
    &fusion_export_anchor_5,
    &fusion_export_anchor_6,
    &fusion_export_anchor_7,
    &fusion_export_anchor_8,
    0,
};
#elif defined(__aarch64__)
extern char fusion_export_anchor_0 __asm__("ClearDownloadCache");
extern char fusion_export_anchor_1 __asm__("CopyPDBs");
extern char fusion_export_anchor_2 __asm__("CreateApplicationContext");
extern char fusion_export_anchor_3 __asm__("CreateAssemblyCache");
extern char fusion_export_anchor_4 __asm__("CreateAssemblyEnum");
extern char fusion_export_anchor_5 __asm__("CreateAssemblyNameObject");
extern char fusion_export_anchor_6 __asm__("CreateInstallReferenceEnum");
extern char fusion_export_anchor_7 __asm__("GetCachePath");
extern char fusion_export_anchor_8 __asm__("InitializeFusion");
__attribute__((used)) static const void *const fusion_export_anchors[] = {
    &fusion_export_anchor_0,
    &fusion_export_anchor_1,
    &fusion_export_anchor_2,
    &fusion_export_anchor_3,
    &fusion_export_anchor_4,
    &fusion_export_anchor_5,
    &fusion_export_anchor_6,
    &fusion_export_anchor_7,
    &fusion_export_anchor_8,
    0,
};
#endif
