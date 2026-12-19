/* vssapi is Rust (sdk/lib/rust/vssapi-rust); a CMake target needs one TU. */
typedef int vssapi_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char vssapi_export_anchor_0 __asm__("_CreateVssBackupComponentsInternal@4");
extern char vssapi_export_anchor_1 __asm__("_VSSAPI_CVssWriter_Initialize");
extern char vssapi_export_anchor_2 __asm__("_VSSAPI_CVssWriter_Subscribe");
extern char vssapi_export_anchor_3 __asm__("_VSSAPI_CVssWriter_Unsubscribe");
extern char vssapi_export_anchor_4 __asm__("_VSSAPI_CVssWriter_default_ctor");
extern char vssapi_export_anchor_5 __asm__("_VSSAPI_CVssWriter_dtor");
extern char vssapi_export_anchor_6 __asm__("_VSSAPI_CreateVssBackupComponents@4");
__attribute__((used)) static const void *const vssapi_export_anchors[] = {
    &vssapi_export_anchor_0,
    &vssapi_export_anchor_1,
    &vssapi_export_anchor_2,
    &vssapi_export_anchor_3,
    &vssapi_export_anchor_4,
    &vssapi_export_anchor_5,
    &vssapi_export_anchor_6,
    0,
};
#elif defined(__x86_64__)
extern char vssapi_export_anchor_0 __asm__("CreateVssBackupComponentsInternal");
__attribute__((used)) static const void *const vssapi_export_anchors[] = {
    &vssapi_export_anchor_0,
    0,
};
#elif defined(__aarch64__)
extern char vssapi_export_anchor_0 __asm__("CreateVssBackupComponentsInternal");
__attribute__((used)) static const void *const vssapi_export_anchors[] = {
    &vssapi_export_anchor_0,
    0,
};
#endif
