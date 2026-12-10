/* xmllite is Rust (sdk/lib/rust/xmllite-rust); a CMake target needs one TU. */
typedef int xmllite_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char xmllite_export_anchor_0 __asm__("_CreateXmlReader@12");
extern char xmllite_export_anchor_1 __asm__("_CreateXmlReaderInputWithEncodingCodePage@24");
extern char xmllite_export_anchor_2 __asm__("_CreateXmlReaderInputWithEncodingName@24");
extern char xmllite_export_anchor_3 __asm__("_CreateXmlWriter@12");
extern char xmllite_export_anchor_4 __asm__("_CreateXmlWriterOutputWithEncodingCodePage@16");
extern char xmllite_export_anchor_5 __asm__("_CreateXmlWriterOutputWithEncodingName@16");
__attribute__((used)) static const void *const xmllite_export_anchors[] = {
    &xmllite_export_anchor_0,
    &xmllite_export_anchor_1,
    &xmllite_export_anchor_2,
    &xmllite_export_anchor_3,
    &xmllite_export_anchor_4,
    &xmllite_export_anchor_5,
    0,
};
#elif defined(__x86_64__)
extern char xmllite_export_anchor_0 __asm__("CreateXmlReader");
extern char xmllite_export_anchor_1 __asm__("CreateXmlReaderInputWithEncodingCodePage");
extern char xmllite_export_anchor_2 __asm__("CreateXmlReaderInputWithEncodingName");
extern char xmllite_export_anchor_3 __asm__("CreateXmlWriter");
extern char xmllite_export_anchor_4 __asm__("CreateXmlWriterOutputWithEncodingCodePage");
extern char xmllite_export_anchor_5 __asm__("CreateXmlWriterOutputWithEncodingName");
__attribute__((used)) static const void *const xmllite_export_anchors[] = {
    &xmllite_export_anchor_0,
    &xmllite_export_anchor_1,
    &xmllite_export_anchor_2,
    &xmllite_export_anchor_3,
    &xmllite_export_anchor_4,
    &xmllite_export_anchor_5,
    0,
};
#elif defined(__aarch64__)
extern char xmllite_export_anchor_0 __asm__("CreateXmlReader");
extern char xmllite_export_anchor_1 __asm__("CreateXmlReaderInputWithEncodingCodePage");
extern char xmllite_export_anchor_2 __asm__("CreateXmlReaderInputWithEncodingName");
extern char xmllite_export_anchor_3 __asm__("CreateXmlWriter");
extern char xmllite_export_anchor_4 __asm__("CreateXmlWriterOutputWithEncodingCodePage");
extern char xmllite_export_anchor_5 __asm__("CreateXmlWriterOutputWithEncodingName");
__attribute__((used)) static const void *const xmllite_export_anchors[] = {
    &xmllite_export_anchor_0,
    &xmllite_export_anchor_1,
    &xmllite_export_anchor_2,
    &xmllite_export_anchor_3,
    &xmllite_export_anchor_4,
    &xmllite_export_anchor_5,
    0,
};
#endif
