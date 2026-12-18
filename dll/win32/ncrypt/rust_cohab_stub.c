/* ncrypt is Rust (sdk/lib/rust/ncrypt-rust); a CMake target needs one TU. */
typedef int ncrypt_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char ncrypt_export_anchor_0 __asm__("_NCryptCreateClaim@32");
extern char ncrypt_export_anchor_1 __asm__("_NCryptCreatePersistedKey@24");
extern char ncrypt_export_anchor_2 __asm__("_NCryptDecrypt@32");
extern char ncrypt_export_anchor_3 __asm__("_NCryptDeleteKey@8");
extern char ncrypt_export_anchor_4 __asm__("_NCryptEncrypt@32");
extern char ncrypt_export_anchor_5 __asm__("_NCryptEnumAlgorithms@20");
extern char ncrypt_export_anchor_6 __asm__("_NCryptEnumKeys@20");
extern char ncrypt_export_anchor_7 __asm__("_NCryptExportKey@32");
extern char ncrypt_export_anchor_8 __asm__("_NCryptFinalizeKey@8");
extern char ncrypt_export_anchor_9 __asm__("_NCryptFreeBuffer@4");
extern char ncrypt_export_anchor_10 __asm__("_NCryptFreeObject@4");
extern char ncrypt_export_anchor_11 __asm__("_NCryptGetProperty@24");
extern char ncrypt_export_anchor_12 __asm__("_NCryptImportKey@32");
extern char ncrypt_export_anchor_13 __asm__("_NCryptIsAlgSupported@12");
extern char ncrypt_export_anchor_14 __asm__("_NCryptIsKeyHandle@4");
extern char ncrypt_export_anchor_15 __asm__("_NCryptOpenKey@20");
extern char ncrypt_export_anchor_16 __asm__("_NCryptOpenStorageProvider@12");
extern char ncrypt_export_anchor_17 __asm__("_NCryptSetProperty@20");
extern char ncrypt_export_anchor_18 __asm__("_NCryptSignHash@32");
extern char ncrypt_export_anchor_19 __asm__("_NCryptVerifySignature@28");
__attribute__((used)) static const void *const ncrypt_export_anchors[] = {
    &ncrypt_export_anchor_0,
    &ncrypt_export_anchor_1,
    &ncrypt_export_anchor_2,
    &ncrypt_export_anchor_3,
    &ncrypt_export_anchor_4,
    &ncrypt_export_anchor_5,
    &ncrypt_export_anchor_6,
    &ncrypt_export_anchor_7,
    &ncrypt_export_anchor_8,
    &ncrypt_export_anchor_9,
    &ncrypt_export_anchor_10,
    &ncrypt_export_anchor_11,
    &ncrypt_export_anchor_12,
    &ncrypt_export_anchor_13,
    &ncrypt_export_anchor_14,
    &ncrypt_export_anchor_15,
    &ncrypt_export_anchor_16,
    &ncrypt_export_anchor_17,
    &ncrypt_export_anchor_18,
    &ncrypt_export_anchor_19,
    0,
};
#elif defined(__x86_64__)
extern char ncrypt_export_anchor_0 __asm__("NCryptCreateClaim");
extern char ncrypt_export_anchor_1 __asm__("NCryptCreatePersistedKey");
extern char ncrypt_export_anchor_2 __asm__("NCryptDecrypt");
extern char ncrypt_export_anchor_3 __asm__("NCryptDeleteKey");
extern char ncrypt_export_anchor_4 __asm__("NCryptEncrypt");
extern char ncrypt_export_anchor_5 __asm__("NCryptEnumAlgorithms");
extern char ncrypt_export_anchor_6 __asm__("NCryptEnumKeys");
extern char ncrypt_export_anchor_7 __asm__("NCryptExportKey");
extern char ncrypt_export_anchor_8 __asm__("NCryptFinalizeKey");
extern char ncrypt_export_anchor_9 __asm__("NCryptFreeBuffer");
extern char ncrypt_export_anchor_10 __asm__("NCryptFreeObject");
extern char ncrypt_export_anchor_11 __asm__("NCryptGetProperty");
extern char ncrypt_export_anchor_12 __asm__("NCryptImportKey");
extern char ncrypt_export_anchor_13 __asm__("NCryptIsAlgSupported");
extern char ncrypt_export_anchor_14 __asm__("NCryptIsKeyHandle");
extern char ncrypt_export_anchor_15 __asm__("NCryptOpenKey");
extern char ncrypt_export_anchor_16 __asm__("NCryptOpenStorageProvider");
extern char ncrypt_export_anchor_17 __asm__("NCryptSetProperty");
extern char ncrypt_export_anchor_18 __asm__("NCryptSignHash");
extern char ncrypt_export_anchor_19 __asm__("NCryptVerifySignature");
__attribute__((used)) static const void *const ncrypt_export_anchors[] = {
    &ncrypt_export_anchor_0,
    &ncrypt_export_anchor_1,
    &ncrypt_export_anchor_2,
    &ncrypt_export_anchor_3,
    &ncrypt_export_anchor_4,
    &ncrypt_export_anchor_5,
    &ncrypt_export_anchor_6,
    &ncrypt_export_anchor_7,
    &ncrypt_export_anchor_8,
    &ncrypt_export_anchor_9,
    &ncrypt_export_anchor_10,
    &ncrypt_export_anchor_11,
    &ncrypt_export_anchor_12,
    &ncrypt_export_anchor_13,
    &ncrypt_export_anchor_14,
    &ncrypt_export_anchor_15,
    &ncrypt_export_anchor_16,
    &ncrypt_export_anchor_17,
    &ncrypt_export_anchor_18,
    &ncrypt_export_anchor_19,
    0,
};
#elif defined(__aarch64__)
extern char ncrypt_export_anchor_0 __asm__("NCryptCreateClaim");
extern char ncrypt_export_anchor_1 __asm__("NCryptCreatePersistedKey");
extern char ncrypt_export_anchor_2 __asm__("NCryptDecrypt");
extern char ncrypt_export_anchor_3 __asm__("NCryptDeleteKey");
extern char ncrypt_export_anchor_4 __asm__("NCryptEncrypt");
extern char ncrypt_export_anchor_5 __asm__("NCryptEnumAlgorithms");
extern char ncrypt_export_anchor_6 __asm__("NCryptEnumKeys");
extern char ncrypt_export_anchor_7 __asm__("NCryptExportKey");
extern char ncrypt_export_anchor_8 __asm__("NCryptFinalizeKey");
extern char ncrypt_export_anchor_9 __asm__("NCryptFreeBuffer");
extern char ncrypt_export_anchor_10 __asm__("NCryptFreeObject");
extern char ncrypt_export_anchor_11 __asm__("NCryptGetProperty");
extern char ncrypt_export_anchor_12 __asm__("NCryptImportKey");
extern char ncrypt_export_anchor_13 __asm__("NCryptIsAlgSupported");
extern char ncrypt_export_anchor_14 __asm__("NCryptIsKeyHandle");
extern char ncrypt_export_anchor_15 __asm__("NCryptOpenKey");
extern char ncrypt_export_anchor_16 __asm__("NCryptOpenStorageProvider");
extern char ncrypt_export_anchor_17 __asm__("NCryptSetProperty");
extern char ncrypt_export_anchor_18 __asm__("NCryptSignHash");
extern char ncrypt_export_anchor_19 __asm__("NCryptVerifySignature");
__attribute__((used)) static const void *const ncrypt_export_anchors[] = {
    &ncrypt_export_anchor_0,
    &ncrypt_export_anchor_1,
    &ncrypt_export_anchor_2,
    &ncrypt_export_anchor_3,
    &ncrypt_export_anchor_4,
    &ncrypt_export_anchor_5,
    &ncrypt_export_anchor_6,
    &ncrypt_export_anchor_7,
    &ncrypt_export_anchor_8,
    &ncrypt_export_anchor_9,
    &ncrypt_export_anchor_10,
    &ncrypt_export_anchor_11,
    &ncrypt_export_anchor_12,
    &ncrypt_export_anchor_13,
    &ncrypt_export_anchor_14,
    &ncrypt_export_anchor_15,
    &ncrypt_export_anchor_16,
    &ncrypt_export_anchor_17,
    &ncrypt_export_anchor_18,
    &ncrypt_export_anchor_19,
    0,
};
#endif
