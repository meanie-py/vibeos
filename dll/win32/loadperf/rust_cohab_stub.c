/* loadperf is Rust (sdk/lib/rust/loadperf-rust); a CMake target needs one TU. */
typedef int loadperf_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char loadperf_export_anchor_0 __asm__("_BackupPerfRegistryToFileW@8");
extern char loadperf_export_anchor_1 __asm__("_InstallPerfDllA@12");
extern char loadperf_export_anchor_2 __asm__("_InstallPerfDllW@12");
extern char loadperf_export_anchor_3 __asm__("_LoadMofFromInstalledServiceA@12");
extern char loadperf_export_anchor_4 __asm__("_LoadMofFromInstalledServiceW@12");
extern char loadperf_export_anchor_5 __asm__("_LoadPerfCounterTextStringsA@8");
extern char loadperf_export_anchor_6 __asm__("_LoadPerfCounterTextStringsW@8");
extern char loadperf_export_anchor_7 __asm__("_RestorePerfRegistryFromFileW@8");
extern char loadperf_export_anchor_8 __asm__("_SetServiceAsTrustedA@8");
extern char loadperf_export_anchor_9 __asm__("_SetServiceAsTrustedW@8");
extern char loadperf_export_anchor_10 __asm__("_UnloadPerfCounterTextStringsA@8");
extern char loadperf_export_anchor_11 __asm__("_UnloadPerfCounterTextStringsW@8");
extern char loadperf_export_anchor_12 __asm__("_UpdatePerfNameFilesA@16");
extern char loadperf_export_anchor_13 __asm__("_UpdatePerfNameFilesW@16");
__attribute__((used)) static const void *const loadperf_export_anchors[] = {
    &loadperf_export_anchor_0,
    &loadperf_export_anchor_1,
    &loadperf_export_anchor_2,
    &loadperf_export_anchor_3,
    &loadperf_export_anchor_4,
    &loadperf_export_anchor_5,
    &loadperf_export_anchor_6,
    &loadperf_export_anchor_7,
    &loadperf_export_anchor_8,
    &loadperf_export_anchor_9,
    &loadperf_export_anchor_10,
    &loadperf_export_anchor_11,
    &loadperf_export_anchor_12,
    &loadperf_export_anchor_13,
    0,
};
#elif defined(__x86_64__)
extern char loadperf_export_anchor_0 __asm__("BackupPerfRegistryToFileW");
extern char loadperf_export_anchor_1 __asm__("InstallPerfDllA");
extern char loadperf_export_anchor_2 __asm__("InstallPerfDllW");
extern char loadperf_export_anchor_3 __asm__("LoadMofFromInstalledServiceA");
extern char loadperf_export_anchor_4 __asm__("LoadMofFromInstalledServiceW");
extern char loadperf_export_anchor_5 __asm__("LoadPerfCounterTextStringsA");
extern char loadperf_export_anchor_6 __asm__("LoadPerfCounterTextStringsW");
extern char loadperf_export_anchor_7 __asm__("RestorePerfRegistryFromFileW");
extern char loadperf_export_anchor_8 __asm__("SetServiceAsTrustedA");
extern char loadperf_export_anchor_9 __asm__("SetServiceAsTrustedW");
extern char loadperf_export_anchor_10 __asm__("UnloadPerfCounterTextStringsA");
extern char loadperf_export_anchor_11 __asm__("UnloadPerfCounterTextStringsW");
extern char loadperf_export_anchor_12 __asm__("UpdatePerfNameFilesA");
extern char loadperf_export_anchor_13 __asm__("UpdatePerfNameFilesW");
__attribute__((used)) static const void *const loadperf_export_anchors[] = {
    &loadperf_export_anchor_0,
    &loadperf_export_anchor_1,
    &loadperf_export_anchor_2,
    &loadperf_export_anchor_3,
    &loadperf_export_anchor_4,
    &loadperf_export_anchor_5,
    &loadperf_export_anchor_6,
    &loadperf_export_anchor_7,
    &loadperf_export_anchor_8,
    &loadperf_export_anchor_9,
    &loadperf_export_anchor_10,
    &loadperf_export_anchor_11,
    &loadperf_export_anchor_12,
    &loadperf_export_anchor_13,
    0,
};
#elif defined(__aarch64__)
extern char loadperf_export_anchor_0 __asm__("BackupPerfRegistryToFileW");
extern char loadperf_export_anchor_1 __asm__("InstallPerfDllA");
extern char loadperf_export_anchor_2 __asm__("InstallPerfDllW");
extern char loadperf_export_anchor_3 __asm__("LoadMofFromInstalledServiceA");
extern char loadperf_export_anchor_4 __asm__("LoadMofFromInstalledServiceW");
extern char loadperf_export_anchor_5 __asm__("LoadPerfCounterTextStringsA");
extern char loadperf_export_anchor_6 __asm__("LoadPerfCounterTextStringsW");
extern char loadperf_export_anchor_7 __asm__("RestorePerfRegistryFromFileW");
extern char loadperf_export_anchor_8 __asm__("SetServiceAsTrustedA");
extern char loadperf_export_anchor_9 __asm__("SetServiceAsTrustedW");
extern char loadperf_export_anchor_10 __asm__("UnloadPerfCounterTextStringsA");
extern char loadperf_export_anchor_11 __asm__("UnloadPerfCounterTextStringsW");
extern char loadperf_export_anchor_12 __asm__("UpdatePerfNameFilesA");
extern char loadperf_export_anchor_13 __asm__("UpdatePerfNameFilesW");
__attribute__((used)) static const void *const loadperf_export_anchors[] = {
    &loadperf_export_anchor_0,
    &loadperf_export_anchor_1,
    &loadperf_export_anchor_2,
    &loadperf_export_anchor_3,
    &loadperf_export_anchor_4,
    &loadperf_export_anchor_5,
    &loadperf_export_anchor_6,
    &loadperf_export_anchor_7,
    &loadperf_export_anchor_8,
    &loadperf_export_anchor_9,
    &loadperf_export_anchor_10,
    &loadperf_export_anchor_11,
    &loadperf_export_anchor_12,
    &loadperf_export_anchor_13,
    0,
};
#endif
