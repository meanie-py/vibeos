/* url is Rust (sdk/lib/rust/url-rust); a CMake target needs one TU. */
typedef int url_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char url_export_anchor_0 __asm__("_AddMIMEFileTypesPS@8");
extern char url_export_anchor_1 __asm__("_FileProtocolHandlerA@16");
extern char url_export_anchor_2 __asm__("_InetIsOffline@4");
extern char url_export_anchor_3 __asm__("_OpenURLA@16");
extern char url_export_anchor_4 __asm__("_TelnetProtocolHandlerA@8");
__attribute__((used)) static const void *const url_export_anchors[] = {
    &url_export_anchor_0,
    &url_export_anchor_1,
    &url_export_anchor_2,
    &url_export_anchor_3,
    &url_export_anchor_4,
    0,
};
#elif defined(__x86_64__)
extern char url_export_anchor_0 __asm__("AddMIMEFileTypesPS");
extern char url_export_anchor_1 __asm__("FileProtocolHandlerA");
extern char url_export_anchor_2 __asm__("InetIsOffline");
extern char url_export_anchor_3 __asm__("OpenURLA");
extern char url_export_anchor_4 __asm__("TelnetProtocolHandlerA");
__attribute__((used)) static const void *const url_export_anchors[] = {
    &url_export_anchor_0,
    &url_export_anchor_1,
    &url_export_anchor_2,
    &url_export_anchor_3,
    &url_export_anchor_4,
    0,
};
#elif defined(__aarch64__)
extern char url_export_anchor_0 __asm__("AddMIMEFileTypesPS");
extern char url_export_anchor_1 __asm__("FileProtocolHandlerA");
extern char url_export_anchor_2 __asm__("InetIsOffline");
extern char url_export_anchor_3 __asm__("OpenURLA");
extern char url_export_anchor_4 __asm__("TelnetProtocolHandlerA");
__attribute__((used)) static const void *const url_export_anchors[] = {
    &url_export_anchor_0,
    &url_export_anchor_1,
    &url_export_anchor_2,
    &url_export_anchor_3,
    &url_export_anchor_4,
    0,
};
#endif
