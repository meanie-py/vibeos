/* wmvcore is Rust (sdk/lib/rust/wmvcore-rust); a CMake target needs one TU. */
typedef int wmvcore_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char wmvcore_export_anchor_0 __asm__("_DllRegisterServer@0");
extern char wmvcore_export_anchor_1 __asm__("_WMCheckURLExtension@4");
extern char wmvcore_export_anchor_2 __asm__("_WMCheckURLScheme@4");
extern char wmvcore_export_anchor_3 __asm__("_WMCreateBackupRestorer@8");
extern char wmvcore_export_anchor_4 __asm__("_WMCreateEditor@4");
extern char wmvcore_export_anchor_5 __asm__("_WMCreateProfileManager@4");
extern char wmvcore_export_anchor_6 __asm__("_WMCreateReader@12");
extern char wmvcore_export_anchor_7 __asm__("_WMCreateReaderPriv@4");
extern char wmvcore_export_anchor_8 __asm__("_WMCreateSyncReader@12");
extern char wmvcore_export_anchor_9 __asm__("_WMCreateSyncReaderPriv@4");
extern char wmvcore_export_anchor_10 __asm__("_WMCreateWriter@8");
extern char wmvcore_export_anchor_11 __asm__("_WMCreateWriterPriv@4");
__attribute__((used)) static const void *const wmvcore_export_anchors[] = {
    &wmvcore_export_anchor_0,
    &wmvcore_export_anchor_1,
    &wmvcore_export_anchor_2,
    &wmvcore_export_anchor_3,
    &wmvcore_export_anchor_4,
    &wmvcore_export_anchor_5,
    &wmvcore_export_anchor_6,
    &wmvcore_export_anchor_7,
    &wmvcore_export_anchor_8,
    &wmvcore_export_anchor_9,
    &wmvcore_export_anchor_10,
    &wmvcore_export_anchor_11,
    0,
};
#elif defined(__x86_64__)
extern char wmvcore_export_anchor_0 __asm__("DllRegisterServer");
extern char wmvcore_export_anchor_1 __asm__("WMCheckURLExtension");
extern char wmvcore_export_anchor_2 __asm__("WMCheckURLScheme");
extern char wmvcore_export_anchor_3 __asm__("WMCreateBackupRestorer");
extern char wmvcore_export_anchor_4 __asm__("WMCreateEditor");
extern char wmvcore_export_anchor_5 __asm__("WMCreateProfileManager");
extern char wmvcore_export_anchor_6 __asm__("WMCreateReader");
extern char wmvcore_export_anchor_7 __asm__("WMCreateReaderPriv");
extern char wmvcore_export_anchor_8 __asm__("WMCreateSyncReader");
extern char wmvcore_export_anchor_9 __asm__("WMCreateSyncReaderPriv");
extern char wmvcore_export_anchor_10 __asm__("WMCreateWriter");
extern char wmvcore_export_anchor_11 __asm__("WMCreateWriterPriv");
__attribute__((used)) static const void *const wmvcore_export_anchors[] = {
    &wmvcore_export_anchor_0,
    &wmvcore_export_anchor_1,
    &wmvcore_export_anchor_2,
    &wmvcore_export_anchor_3,
    &wmvcore_export_anchor_4,
    &wmvcore_export_anchor_5,
    &wmvcore_export_anchor_6,
    &wmvcore_export_anchor_7,
    &wmvcore_export_anchor_8,
    &wmvcore_export_anchor_9,
    &wmvcore_export_anchor_10,
    &wmvcore_export_anchor_11,
    0,
};
#elif defined(__aarch64__)
extern char wmvcore_export_anchor_0 __asm__("DllRegisterServer");
extern char wmvcore_export_anchor_1 __asm__("WMCheckURLExtension");
extern char wmvcore_export_anchor_2 __asm__("WMCheckURLScheme");
extern char wmvcore_export_anchor_3 __asm__("WMCreateBackupRestorer");
extern char wmvcore_export_anchor_4 __asm__("WMCreateEditor");
extern char wmvcore_export_anchor_5 __asm__("WMCreateProfileManager");
extern char wmvcore_export_anchor_6 __asm__("WMCreateReader");
extern char wmvcore_export_anchor_7 __asm__("WMCreateReaderPriv");
extern char wmvcore_export_anchor_8 __asm__("WMCreateSyncReader");
extern char wmvcore_export_anchor_9 __asm__("WMCreateSyncReaderPriv");
extern char wmvcore_export_anchor_10 __asm__("WMCreateWriter");
extern char wmvcore_export_anchor_11 __asm__("WMCreateWriterPriv");
__attribute__((used)) static const void *const wmvcore_export_anchors[] = {
    &wmvcore_export_anchor_0,
    &wmvcore_export_anchor_1,
    &wmvcore_export_anchor_2,
    &wmvcore_export_anchor_3,
    &wmvcore_export_anchor_4,
    &wmvcore_export_anchor_5,
    &wmvcore_export_anchor_6,
    &wmvcore_export_anchor_7,
    &wmvcore_export_anchor_8,
    &wmvcore_export_anchor_9,
    &wmvcore_export_anchor_10,
    &wmvcore_export_anchor_11,
    0,
};
#endif
