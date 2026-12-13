/* rsaenh is Rust (sdk/lib/rust/rsaenh-rust); a CMake target needs one TU. */
typedef int rsaenh_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char rsaenh_export_anchor_0 __asm__("_DllRegisterServer@0");
extern char rsaenh_export_anchor_1 __asm__("_DllUnregisterServer@0");
extern char rsaenh_export_anchor_2 __asm__("_RSAENH_CPAcquireContext@16");
extern char rsaenh_export_anchor_3 __asm__("_RSAENH_CPCreateHash@20");
extern char rsaenh_export_anchor_4 __asm__("_RSAENH_CPDecrypt@28");
extern char rsaenh_export_anchor_5 __asm__("_RSAENH_CPDeriveKey@20");
extern char rsaenh_export_anchor_6 __asm__("_RSAENH_CPDestroyHash@8");
extern char rsaenh_export_anchor_7 __asm__("_RSAENH_CPDestroyKey@8");
extern char rsaenh_export_anchor_8 __asm__("_RSAENH_CPDuplicateHash@20");
extern char rsaenh_export_anchor_9 __asm__("_RSAENH_CPDuplicateKey@20");
extern char rsaenh_export_anchor_10 __asm__("_RSAENH_CPEncrypt@32");
extern char rsaenh_export_anchor_11 __asm__("_RSAENH_CPExportKey@28");
extern char rsaenh_export_anchor_12 __asm__("_RSAENH_CPGenKey@16");
extern char rsaenh_export_anchor_13 __asm__("_RSAENH_CPGenRandom@12");
extern char rsaenh_export_anchor_14 __asm__("_RSAENH_CPGetHashParam@24");
extern char rsaenh_export_anchor_15 __asm__("_RSAENH_CPGetKeyParam@24");
extern char rsaenh_export_anchor_16 __asm__("_RSAENH_CPGetProvParam@20");
extern char rsaenh_export_anchor_17 __asm__("_RSAENH_CPGetUserKey@12");
extern char rsaenh_export_anchor_18 __asm__("_RSAENH_CPHashData@20");
extern char rsaenh_export_anchor_19 __asm__("_RSAENH_CPHashSessionKey@16");
extern char rsaenh_export_anchor_20 __asm__("_RSAENH_CPImportKey@24");
extern char rsaenh_export_anchor_21 __asm__("_RSAENH_CPReleaseContext@8");
extern char rsaenh_export_anchor_22 __asm__("_RSAENH_CPSetHashParam@20");
extern char rsaenh_export_anchor_23 __asm__("_RSAENH_CPSetKeyParam@20");
extern char rsaenh_export_anchor_24 __asm__("_RSAENH_CPSetProvParam@16");
extern char rsaenh_export_anchor_25 __asm__("_RSAENH_CPSignHash@28");
extern char rsaenh_export_anchor_26 __asm__("_RSAENH_CPVerifySignature@28");
__attribute__((used)) static const void *const rsaenh_export_anchors[] = {
    &rsaenh_export_anchor_0,
    &rsaenh_export_anchor_1,
    &rsaenh_export_anchor_2,
    &rsaenh_export_anchor_3,
    &rsaenh_export_anchor_4,
    &rsaenh_export_anchor_5,
    &rsaenh_export_anchor_6,
    &rsaenh_export_anchor_7,
    &rsaenh_export_anchor_8,
    &rsaenh_export_anchor_9,
    &rsaenh_export_anchor_10,
    &rsaenh_export_anchor_11,
    &rsaenh_export_anchor_12,
    &rsaenh_export_anchor_13,
    &rsaenh_export_anchor_14,
    &rsaenh_export_anchor_15,
    &rsaenh_export_anchor_16,
    &rsaenh_export_anchor_17,
    &rsaenh_export_anchor_18,
    &rsaenh_export_anchor_19,
    &rsaenh_export_anchor_20,
    &rsaenh_export_anchor_21,
    &rsaenh_export_anchor_22,
    &rsaenh_export_anchor_23,
    &rsaenh_export_anchor_24,
    &rsaenh_export_anchor_25,
    &rsaenh_export_anchor_26,
    0,
};
#elif defined(__x86_64__)
extern char rsaenh_export_anchor_0 __asm__("DllRegisterServer");
extern char rsaenh_export_anchor_1 __asm__("DllUnregisterServer");
extern char rsaenh_export_anchor_2 __asm__("RSAENH_CPAcquireContext");
extern char rsaenh_export_anchor_3 __asm__("RSAENH_CPCreateHash");
extern char rsaenh_export_anchor_4 __asm__("RSAENH_CPDecrypt");
extern char rsaenh_export_anchor_5 __asm__("RSAENH_CPDeriveKey");
extern char rsaenh_export_anchor_6 __asm__("RSAENH_CPDestroyHash");
extern char rsaenh_export_anchor_7 __asm__("RSAENH_CPDestroyKey");
extern char rsaenh_export_anchor_8 __asm__("RSAENH_CPDuplicateHash");
extern char rsaenh_export_anchor_9 __asm__("RSAENH_CPDuplicateKey");
extern char rsaenh_export_anchor_10 __asm__("RSAENH_CPEncrypt");
extern char rsaenh_export_anchor_11 __asm__("RSAENH_CPExportKey");
extern char rsaenh_export_anchor_12 __asm__("RSAENH_CPGenKey");
extern char rsaenh_export_anchor_13 __asm__("RSAENH_CPGenRandom");
extern char rsaenh_export_anchor_14 __asm__("RSAENH_CPGetHashParam");
extern char rsaenh_export_anchor_15 __asm__("RSAENH_CPGetKeyParam");
extern char rsaenh_export_anchor_16 __asm__("RSAENH_CPGetProvParam");
extern char rsaenh_export_anchor_17 __asm__("RSAENH_CPGetUserKey");
extern char rsaenh_export_anchor_18 __asm__("RSAENH_CPHashData");
extern char rsaenh_export_anchor_19 __asm__("RSAENH_CPHashSessionKey");
extern char rsaenh_export_anchor_20 __asm__("RSAENH_CPImportKey");
extern char rsaenh_export_anchor_21 __asm__("RSAENH_CPReleaseContext");
extern char rsaenh_export_anchor_22 __asm__("RSAENH_CPSetHashParam");
extern char rsaenh_export_anchor_23 __asm__("RSAENH_CPSetKeyParam");
extern char rsaenh_export_anchor_24 __asm__("RSAENH_CPSetProvParam");
extern char rsaenh_export_anchor_25 __asm__("RSAENH_CPSignHash");
extern char rsaenh_export_anchor_26 __asm__("RSAENH_CPVerifySignature");
__attribute__((used)) static const void *const rsaenh_export_anchors[] = {
    &rsaenh_export_anchor_0,
    &rsaenh_export_anchor_1,
    &rsaenh_export_anchor_2,
    &rsaenh_export_anchor_3,
    &rsaenh_export_anchor_4,
    &rsaenh_export_anchor_5,
    &rsaenh_export_anchor_6,
    &rsaenh_export_anchor_7,
    &rsaenh_export_anchor_8,
    &rsaenh_export_anchor_9,
    &rsaenh_export_anchor_10,
    &rsaenh_export_anchor_11,
    &rsaenh_export_anchor_12,
    &rsaenh_export_anchor_13,
    &rsaenh_export_anchor_14,
    &rsaenh_export_anchor_15,
    &rsaenh_export_anchor_16,
    &rsaenh_export_anchor_17,
    &rsaenh_export_anchor_18,
    &rsaenh_export_anchor_19,
    &rsaenh_export_anchor_20,
    &rsaenh_export_anchor_21,
    &rsaenh_export_anchor_22,
    &rsaenh_export_anchor_23,
    &rsaenh_export_anchor_24,
    &rsaenh_export_anchor_25,
    &rsaenh_export_anchor_26,
    0,
};
#elif defined(__aarch64__)
extern char rsaenh_export_anchor_0 __asm__("DllRegisterServer");
extern char rsaenh_export_anchor_1 __asm__("DllUnregisterServer");
extern char rsaenh_export_anchor_2 __asm__("RSAENH_CPAcquireContext");
extern char rsaenh_export_anchor_3 __asm__("RSAENH_CPCreateHash");
extern char rsaenh_export_anchor_4 __asm__("RSAENH_CPDecrypt");
extern char rsaenh_export_anchor_5 __asm__("RSAENH_CPDeriveKey");
extern char rsaenh_export_anchor_6 __asm__("RSAENH_CPDestroyHash");
extern char rsaenh_export_anchor_7 __asm__("RSAENH_CPDestroyKey");
extern char rsaenh_export_anchor_8 __asm__("RSAENH_CPDuplicateHash");
extern char rsaenh_export_anchor_9 __asm__("RSAENH_CPDuplicateKey");
extern char rsaenh_export_anchor_10 __asm__("RSAENH_CPEncrypt");
extern char rsaenh_export_anchor_11 __asm__("RSAENH_CPExportKey");
extern char rsaenh_export_anchor_12 __asm__("RSAENH_CPGenKey");
extern char rsaenh_export_anchor_13 __asm__("RSAENH_CPGenRandom");
extern char rsaenh_export_anchor_14 __asm__("RSAENH_CPGetHashParam");
extern char rsaenh_export_anchor_15 __asm__("RSAENH_CPGetKeyParam");
extern char rsaenh_export_anchor_16 __asm__("RSAENH_CPGetProvParam");
extern char rsaenh_export_anchor_17 __asm__("RSAENH_CPGetUserKey");
extern char rsaenh_export_anchor_18 __asm__("RSAENH_CPHashData");
extern char rsaenh_export_anchor_19 __asm__("RSAENH_CPHashSessionKey");
extern char rsaenh_export_anchor_20 __asm__("RSAENH_CPImportKey");
extern char rsaenh_export_anchor_21 __asm__("RSAENH_CPReleaseContext");
extern char rsaenh_export_anchor_22 __asm__("RSAENH_CPSetHashParam");
extern char rsaenh_export_anchor_23 __asm__("RSAENH_CPSetKeyParam");
extern char rsaenh_export_anchor_24 __asm__("RSAENH_CPSetProvParam");
extern char rsaenh_export_anchor_25 __asm__("RSAENH_CPSignHash");
extern char rsaenh_export_anchor_26 __asm__("RSAENH_CPVerifySignature");
__attribute__((used)) static const void *const rsaenh_export_anchors[] = {
    &rsaenh_export_anchor_0,
    &rsaenh_export_anchor_1,
    &rsaenh_export_anchor_2,
    &rsaenh_export_anchor_3,
    &rsaenh_export_anchor_4,
    &rsaenh_export_anchor_5,
    &rsaenh_export_anchor_6,
    &rsaenh_export_anchor_7,
    &rsaenh_export_anchor_8,
    &rsaenh_export_anchor_9,
    &rsaenh_export_anchor_10,
    &rsaenh_export_anchor_11,
    &rsaenh_export_anchor_12,
    &rsaenh_export_anchor_13,
    &rsaenh_export_anchor_14,
    &rsaenh_export_anchor_15,
    &rsaenh_export_anchor_16,
    &rsaenh_export_anchor_17,
    &rsaenh_export_anchor_18,
    &rsaenh_export_anchor_19,
    &rsaenh_export_anchor_20,
    &rsaenh_export_anchor_21,
    &rsaenh_export_anchor_22,
    &rsaenh_export_anchor_23,
    &rsaenh_export_anchor_24,
    &rsaenh_export_anchor_25,
    &rsaenh_export_anchor_26,
    0,
};
#endif
