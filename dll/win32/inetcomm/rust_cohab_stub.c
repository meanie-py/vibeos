/* inetcomm is Rust (sdk/lib/rust/inetcomm-rust); a CMake target needs one TU. */
typedef int inetcomm_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char inetcomm_export_anchor_0 __asm__("_CreateIMAPTransport@4");
extern char inetcomm_export_anchor_1 __asm__("_CreatePOP3Transport@4");
extern char inetcomm_export_anchor_2 __asm__("_CreateSMTPTransport@4");
extern char inetcomm_export_anchor_3 __asm__("_DllCanUnloadNow@0");
extern char inetcomm_export_anchor_4 __asm__("_DllGetClassObject@12");
extern char inetcomm_export_anchor_5 __asm__("_DllRegisterServer@0");
extern char inetcomm_export_anchor_6 __asm__("_DllUnregisterServer@0");
extern char inetcomm_export_anchor_7 __asm__("_MimeGetAddressFormatW@20");
extern char inetcomm_export_anchor_8 __asm__("_MimeOleCreateMessage@8");
extern char inetcomm_export_anchor_9 __asm__("_MimeOleCreateSecurity@4");
extern char inetcomm_export_anchor_10 __asm__("_MimeOleCreateVirtualStream@4");
extern char inetcomm_export_anchor_11 __asm__("_MimeOleFindCharset@8");
extern char inetcomm_export_anchor_12 __asm__("_MimeOleGetAllocator@4");
extern char inetcomm_export_anchor_13 __asm__("_MimeOleGetCharsetInfo@8");
extern char inetcomm_export_anchor_14 __asm__("_MimeOleGetDefaultCharset@4");
extern char inetcomm_export_anchor_15 __asm__("_MimeOleGetInternat@4");
extern char inetcomm_export_anchor_16 __asm__("_MimeOleGetPropertySchema@4");
extern char inetcomm_export_anchor_17 __asm__("_MimeOleObjectFromMoniker@24");
extern char inetcomm_export_anchor_18 __asm__("_MimeOleSetCompatMode@4");
__attribute__((used)) static const void *const inetcomm_export_anchors[] = {
    &inetcomm_export_anchor_0,
    &inetcomm_export_anchor_1,
    &inetcomm_export_anchor_2,
    &inetcomm_export_anchor_3,
    &inetcomm_export_anchor_4,
    &inetcomm_export_anchor_5,
    &inetcomm_export_anchor_6,
    &inetcomm_export_anchor_7,
    &inetcomm_export_anchor_8,
    &inetcomm_export_anchor_9,
    &inetcomm_export_anchor_10,
    &inetcomm_export_anchor_11,
    &inetcomm_export_anchor_12,
    &inetcomm_export_anchor_13,
    &inetcomm_export_anchor_14,
    &inetcomm_export_anchor_15,
    &inetcomm_export_anchor_16,
    &inetcomm_export_anchor_17,
    &inetcomm_export_anchor_18,
    0,
};
#elif defined(__x86_64__)
extern char inetcomm_export_anchor_0 __asm__("CreateIMAPTransport");
extern char inetcomm_export_anchor_1 __asm__("CreatePOP3Transport");
extern char inetcomm_export_anchor_2 __asm__("CreateSMTPTransport");
extern char inetcomm_export_anchor_3 __asm__("DllCanUnloadNow");
extern char inetcomm_export_anchor_4 __asm__("DllGetClassObject");
extern char inetcomm_export_anchor_5 __asm__("DllRegisterServer");
extern char inetcomm_export_anchor_6 __asm__("DllUnregisterServer");
extern char inetcomm_export_anchor_7 __asm__("MimeGetAddressFormatW");
extern char inetcomm_export_anchor_8 __asm__("MimeOleCreateMessage");
extern char inetcomm_export_anchor_9 __asm__("MimeOleCreateSecurity");
extern char inetcomm_export_anchor_10 __asm__("MimeOleCreateVirtualStream");
extern char inetcomm_export_anchor_11 __asm__("MimeOleFindCharset");
extern char inetcomm_export_anchor_12 __asm__("MimeOleGetAllocator");
extern char inetcomm_export_anchor_13 __asm__("MimeOleGetCharsetInfo");
extern char inetcomm_export_anchor_14 __asm__("MimeOleGetDefaultCharset");
extern char inetcomm_export_anchor_15 __asm__("MimeOleGetInternat");
extern char inetcomm_export_anchor_16 __asm__("MimeOleGetPropertySchema");
extern char inetcomm_export_anchor_17 __asm__("MimeOleObjectFromMoniker");
extern char inetcomm_export_anchor_18 __asm__("MimeOleSetCompatMode");
__attribute__((used)) static const void *const inetcomm_export_anchors[] = {
    &inetcomm_export_anchor_0,
    &inetcomm_export_anchor_1,
    &inetcomm_export_anchor_2,
    &inetcomm_export_anchor_3,
    &inetcomm_export_anchor_4,
    &inetcomm_export_anchor_5,
    &inetcomm_export_anchor_6,
    &inetcomm_export_anchor_7,
    &inetcomm_export_anchor_8,
    &inetcomm_export_anchor_9,
    &inetcomm_export_anchor_10,
    &inetcomm_export_anchor_11,
    &inetcomm_export_anchor_12,
    &inetcomm_export_anchor_13,
    &inetcomm_export_anchor_14,
    &inetcomm_export_anchor_15,
    &inetcomm_export_anchor_16,
    &inetcomm_export_anchor_17,
    &inetcomm_export_anchor_18,
    0,
};
#elif defined(__aarch64__)
extern char inetcomm_export_anchor_0 __asm__("CreateIMAPTransport");
extern char inetcomm_export_anchor_1 __asm__("CreatePOP3Transport");
extern char inetcomm_export_anchor_2 __asm__("CreateSMTPTransport");
extern char inetcomm_export_anchor_3 __asm__("DllCanUnloadNow");
extern char inetcomm_export_anchor_4 __asm__("DllGetClassObject");
extern char inetcomm_export_anchor_5 __asm__("DllRegisterServer");
extern char inetcomm_export_anchor_6 __asm__("DllUnregisterServer");
extern char inetcomm_export_anchor_7 __asm__("MimeGetAddressFormatW");
extern char inetcomm_export_anchor_8 __asm__("MimeOleCreateMessage");
extern char inetcomm_export_anchor_9 __asm__("MimeOleCreateSecurity");
extern char inetcomm_export_anchor_10 __asm__("MimeOleCreateVirtualStream");
extern char inetcomm_export_anchor_11 __asm__("MimeOleFindCharset");
extern char inetcomm_export_anchor_12 __asm__("MimeOleGetAllocator");
extern char inetcomm_export_anchor_13 __asm__("MimeOleGetCharsetInfo");
extern char inetcomm_export_anchor_14 __asm__("MimeOleGetDefaultCharset");
extern char inetcomm_export_anchor_15 __asm__("MimeOleGetInternat");
extern char inetcomm_export_anchor_16 __asm__("MimeOleGetPropertySchema");
extern char inetcomm_export_anchor_17 __asm__("MimeOleObjectFromMoniker");
extern char inetcomm_export_anchor_18 __asm__("MimeOleSetCompatMode");
__attribute__((used)) static const void *const inetcomm_export_anchors[] = {
    &inetcomm_export_anchor_0,
    &inetcomm_export_anchor_1,
    &inetcomm_export_anchor_2,
    &inetcomm_export_anchor_3,
    &inetcomm_export_anchor_4,
    &inetcomm_export_anchor_5,
    &inetcomm_export_anchor_6,
    &inetcomm_export_anchor_7,
    &inetcomm_export_anchor_8,
    &inetcomm_export_anchor_9,
    &inetcomm_export_anchor_10,
    &inetcomm_export_anchor_11,
    &inetcomm_export_anchor_12,
    &inetcomm_export_anchor_13,
    &inetcomm_export_anchor_14,
    &inetcomm_export_anchor_15,
    &inetcomm_export_anchor_16,
    &inetcomm_export_anchor_17,
    &inetcomm_export_anchor_18,
    0,
};
#endif
