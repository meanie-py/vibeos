/* faultrep is Rust (sdk/lib/rust/faultrep-rust); a CMake target needs one TU. */
typedef int faultrep_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char faultrep_export_anchor_0 __asm__("_AddERExcludedApplicationA@4");
extern char faultrep_export_anchor_1 __asm__("_AddERExcludedApplicationW@4");
extern char faultrep_export_anchor_2 __asm__("_ReportFault@8");
__attribute__((used)) static const void *const faultrep_export_anchors[] = {
    &faultrep_export_anchor_0,
    &faultrep_export_anchor_1,
    &faultrep_export_anchor_2,
    0,
};
#elif defined(__x86_64__)
extern char faultrep_export_anchor_0 __asm__("AddERExcludedApplicationA");
extern char faultrep_export_anchor_1 __asm__("AddERExcludedApplicationW");
extern char faultrep_export_anchor_2 __asm__("ReportFault");
__attribute__((used)) static const void *const faultrep_export_anchors[] = {
    &faultrep_export_anchor_0,
    &faultrep_export_anchor_1,
    &faultrep_export_anchor_2,
    0,
};
#elif defined(__aarch64__)
extern char faultrep_export_anchor_0 __asm__("AddERExcludedApplicationA");
extern char faultrep_export_anchor_1 __asm__("AddERExcludedApplicationW");
extern char faultrep_export_anchor_2 __asm__("ReportFault");
__attribute__((used)) static const void *const faultrep_export_anchors[] = {
    &faultrep_export_anchor_0,
    &faultrep_export_anchor_1,
    &faultrep_export_anchor_2,
    0,
};
#endif
