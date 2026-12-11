/* bcrypt is Rust (sdk/lib/rust/bcrypt-rust); a CMake target needs one TU. */
typedef int bcrypt_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char bcrypt_export_anchor_0 __asm__("_BCryptAddContextFunction@20");
extern char bcrypt_export_anchor_1 __asm__("_BCryptAddContextFunctionProvider@24");
extern char bcrypt_export_anchor_2 __asm__("_BCryptCloseAlgorithmProvider@8");
extern char bcrypt_export_anchor_3 __asm__("_BCryptCreateHash@28");
extern char bcrypt_export_anchor_4 __asm__("_BCryptDecrypt@40");
extern char bcrypt_export_anchor_5 __asm__("_BCryptDeriveKey@28");
extern char bcrypt_export_anchor_6 __asm__("_BCryptDeriveKeyCapi@20");
extern char bcrypt_export_anchor_7 __asm__("_BCryptDeriveKeyPBKDF2@40");
extern char bcrypt_export_anchor_8 __asm__("_BCryptDestroyHash@4");
extern char bcrypt_export_anchor_9 __asm__("_BCryptDestroyKey@4");
extern char bcrypt_export_anchor_10 __asm__("_BCryptDestroySecret@4");
extern char bcrypt_export_anchor_11 __asm__("_BCryptDuplicateHash@20");
extern char bcrypt_export_anchor_12 __asm__("_BCryptDuplicateKey@20");
extern char bcrypt_export_anchor_13 __asm__("_BCryptEncrypt@40");
extern char bcrypt_export_anchor_14 __asm__("_BCryptEnumAlgorithms@16");
extern char bcrypt_export_anchor_15 __asm__("_BCryptEnumContextFunctions@20");
extern char bcrypt_export_anchor_16 __asm__("_BCryptExportKey@28");
extern char bcrypt_export_anchor_17 __asm__("_BCryptFinalizeKeyPair@8");
extern char bcrypt_export_anchor_18 __asm__("_BCryptFinishHash@16");
extern char bcrypt_export_anchor_19 __asm__("_BCryptFreeBuffer@4");
extern char bcrypt_export_anchor_20 __asm__("_BCryptGenRandom@16");
extern char bcrypt_export_anchor_21 __asm__("_BCryptGenerateKeyPair@16");
extern char bcrypt_export_anchor_22 __asm__("_BCryptGenerateSymmetricKey@28");
extern char bcrypt_export_anchor_23 __asm__("_BCryptGetFipsAlgorithmMode@4");
extern char bcrypt_export_anchor_24 __asm__("_BCryptGetProperty@24");
extern char bcrypt_export_anchor_25 __asm__("_BCryptHash@28");
extern char bcrypt_export_anchor_26 __asm__("_BCryptHashData@16");
extern char bcrypt_export_anchor_27 __asm__("_BCryptImportKey@36");
extern char bcrypt_export_anchor_28 __asm__("_BCryptImportKeyPair@28");
extern char bcrypt_export_anchor_29 __asm__("_BCryptKeyDerivation@24");
extern char bcrypt_export_anchor_30 __asm__("_BCryptOpenAlgorithmProvider@16");
extern char bcrypt_export_anchor_31 __asm__("_BCryptRegisterProvider@12");
extern char bcrypt_export_anchor_32 __asm__("_BCryptRemoveContextFunction@16");
extern char bcrypt_export_anchor_33 __asm__("_BCryptRemoveContextFunctionProvider@20");
extern char bcrypt_export_anchor_34 __asm__("_BCryptSecretAgreement@16");
extern char bcrypt_export_anchor_35 __asm__("_BCryptSetProperty@20");
extern char bcrypt_export_anchor_36 __asm__("_BCryptSignHash@32");
extern char bcrypt_export_anchor_37 __asm__("_BCryptUnregisterProvider@4");
extern char bcrypt_export_anchor_38 __asm__("_BCryptVerifySignature@28");
__attribute__((used)) static const void *const bcrypt_export_anchors[] = {
    &bcrypt_export_anchor_0,
    &bcrypt_export_anchor_1,
    &bcrypt_export_anchor_2,
    &bcrypt_export_anchor_3,
    &bcrypt_export_anchor_4,
    &bcrypt_export_anchor_5,
    &bcrypt_export_anchor_6,
    &bcrypt_export_anchor_7,
    &bcrypt_export_anchor_8,
    &bcrypt_export_anchor_9,
    &bcrypt_export_anchor_10,
    &bcrypt_export_anchor_11,
    &bcrypt_export_anchor_12,
    &bcrypt_export_anchor_13,
    &bcrypt_export_anchor_14,
    &bcrypt_export_anchor_15,
    &bcrypt_export_anchor_16,
    &bcrypt_export_anchor_17,
    &bcrypt_export_anchor_18,
    &bcrypt_export_anchor_19,
    &bcrypt_export_anchor_20,
    &bcrypt_export_anchor_21,
    &bcrypt_export_anchor_22,
    &bcrypt_export_anchor_23,
    &bcrypt_export_anchor_24,
    &bcrypt_export_anchor_25,
    &bcrypt_export_anchor_26,
    &bcrypt_export_anchor_27,
    &bcrypt_export_anchor_28,
    &bcrypt_export_anchor_29,
    &bcrypt_export_anchor_30,
    &bcrypt_export_anchor_31,
    &bcrypt_export_anchor_32,
    &bcrypt_export_anchor_33,
    &bcrypt_export_anchor_34,
    &bcrypt_export_anchor_35,
    &bcrypt_export_anchor_36,
    &bcrypt_export_anchor_37,
    &bcrypt_export_anchor_38,
    0,
};
#elif defined(__x86_64__)
extern char bcrypt_export_anchor_0 __asm__("BCryptAddContextFunction");
extern char bcrypt_export_anchor_1 __asm__("BCryptAddContextFunctionProvider");
extern char bcrypt_export_anchor_2 __asm__("BCryptCloseAlgorithmProvider");
extern char bcrypt_export_anchor_3 __asm__("BCryptCreateHash");
extern char bcrypt_export_anchor_4 __asm__("BCryptDecrypt");
extern char bcrypt_export_anchor_5 __asm__("BCryptDeriveKey");
extern char bcrypt_export_anchor_6 __asm__("BCryptDeriveKeyCapi");
extern char bcrypt_export_anchor_7 __asm__("BCryptDeriveKeyPBKDF2");
extern char bcrypt_export_anchor_8 __asm__("BCryptDestroyHash");
extern char bcrypt_export_anchor_9 __asm__("BCryptDestroyKey");
extern char bcrypt_export_anchor_10 __asm__("BCryptDestroySecret");
extern char bcrypt_export_anchor_11 __asm__("BCryptDuplicateHash");
extern char bcrypt_export_anchor_12 __asm__("BCryptDuplicateKey");
extern char bcrypt_export_anchor_13 __asm__("BCryptEncrypt");
extern char bcrypt_export_anchor_14 __asm__("BCryptEnumAlgorithms");
extern char bcrypt_export_anchor_15 __asm__("BCryptEnumContextFunctions");
extern char bcrypt_export_anchor_16 __asm__("BCryptExportKey");
extern char bcrypt_export_anchor_17 __asm__("BCryptFinalizeKeyPair");
extern char bcrypt_export_anchor_18 __asm__("BCryptFinishHash");
extern char bcrypt_export_anchor_19 __asm__("BCryptFreeBuffer");
extern char bcrypt_export_anchor_20 __asm__("BCryptGenRandom");
extern char bcrypt_export_anchor_21 __asm__("BCryptGenerateKeyPair");
extern char bcrypt_export_anchor_22 __asm__("BCryptGenerateSymmetricKey");
extern char bcrypt_export_anchor_23 __asm__("BCryptGetFipsAlgorithmMode");
extern char bcrypt_export_anchor_24 __asm__("BCryptGetProperty");
extern char bcrypt_export_anchor_25 __asm__("BCryptHash");
extern char bcrypt_export_anchor_26 __asm__("BCryptHashData");
extern char bcrypt_export_anchor_27 __asm__("BCryptImportKey");
extern char bcrypt_export_anchor_28 __asm__("BCryptImportKeyPair");
extern char bcrypt_export_anchor_29 __asm__("BCryptKeyDerivation");
extern char bcrypt_export_anchor_30 __asm__("BCryptOpenAlgorithmProvider");
extern char bcrypt_export_anchor_31 __asm__("BCryptRegisterProvider");
extern char bcrypt_export_anchor_32 __asm__("BCryptRemoveContextFunction");
extern char bcrypt_export_anchor_33 __asm__("BCryptRemoveContextFunctionProvider");
extern char bcrypt_export_anchor_34 __asm__("BCryptSecretAgreement");
extern char bcrypt_export_anchor_35 __asm__("BCryptSetProperty");
extern char bcrypt_export_anchor_36 __asm__("BCryptSignHash");
extern char bcrypt_export_anchor_37 __asm__("BCryptUnregisterProvider");
extern char bcrypt_export_anchor_38 __asm__("BCryptVerifySignature");
__attribute__((used)) static const void *const bcrypt_export_anchors[] = {
    &bcrypt_export_anchor_0,
    &bcrypt_export_anchor_1,
    &bcrypt_export_anchor_2,
    &bcrypt_export_anchor_3,
    &bcrypt_export_anchor_4,
    &bcrypt_export_anchor_5,
    &bcrypt_export_anchor_6,
    &bcrypt_export_anchor_7,
    &bcrypt_export_anchor_8,
    &bcrypt_export_anchor_9,
    &bcrypt_export_anchor_10,
    &bcrypt_export_anchor_11,
    &bcrypt_export_anchor_12,
    &bcrypt_export_anchor_13,
    &bcrypt_export_anchor_14,
    &bcrypt_export_anchor_15,
    &bcrypt_export_anchor_16,
    &bcrypt_export_anchor_17,
    &bcrypt_export_anchor_18,
    &bcrypt_export_anchor_19,
    &bcrypt_export_anchor_20,
    &bcrypt_export_anchor_21,
    &bcrypt_export_anchor_22,
    &bcrypt_export_anchor_23,
    &bcrypt_export_anchor_24,
    &bcrypt_export_anchor_25,
    &bcrypt_export_anchor_26,
    &bcrypt_export_anchor_27,
    &bcrypt_export_anchor_28,
    &bcrypt_export_anchor_29,
    &bcrypt_export_anchor_30,
    &bcrypt_export_anchor_31,
    &bcrypt_export_anchor_32,
    &bcrypt_export_anchor_33,
    &bcrypt_export_anchor_34,
    &bcrypt_export_anchor_35,
    &bcrypt_export_anchor_36,
    &bcrypt_export_anchor_37,
    &bcrypt_export_anchor_38,
    0,
};
#elif defined(__aarch64__)
extern char bcrypt_export_anchor_0 __asm__("BCryptAddContextFunction");
extern char bcrypt_export_anchor_1 __asm__("BCryptAddContextFunctionProvider");
extern char bcrypt_export_anchor_2 __asm__("BCryptCloseAlgorithmProvider");
extern char bcrypt_export_anchor_3 __asm__("BCryptCreateHash");
extern char bcrypt_export_anchor_4 __asm__("BCryptDecrypt");
extern char bcrypt_export_anchor_5 __asm__("BCryptDeriveKey");
extern char bcrypt_export_anchor_6 __asm__("BCryptDeriveKeyCapi");
extern char bcrypt_export_anchor_7 __asm__("BCryptDeriveKeyPBKDF2");
extern char bcrypt_export_anchor_8 __asm__("BCryptDestroyHash");
extern char bcrypt_export_anchor_9 __asm__("BCryptDestroyKey");
extern char bcrypt_export_anchor_10 __asm__("BCryptDestroySecret");
extern char bcrypt_export_anchor_11 __asm__("BCryptDuplicateHash");
extern char bcrypt_export_anchor_12 __asm__("BCryptDuplicateKey");
extern char bcrypt_export_anchor_13 __asm__("BCryptEncrypt");
extern char bcrypt_export_anchor_14 __asm__("BCryptEnumAlgorithms");
extern char bcrypt_export_anchor_15 __asm__("BCryptEnumContextFunctions");
extern char bcrypt_export_anchor_16 __asm__("BCryptExportKey");
extern char bcrypt_export_anchor_17 __asm__("BCryptFinalizeKeyPair");
extern char bcrypt_export_anchor_18 __asm__("BCryptFinishHash");
extern char bcrypt_export_anchor_19 __asm__("BCryptFreeBuffer");
extern char bcrypt_export_anchor_20 __asm__("BCryptGenRandom");
extern char bcrypt_export_anchor_21 __asm__("BCryptGenerateKeyPair");
extern char bcrypt_export_anchor_22 __asm__("BCryptGenerateSymmetricKey");
extern char bcrypt_export_anchor_23 __asm__("BCryptGetFipsAlgorithmMode");
extern char bcrypt_export_anchor_24 __asm__("BCryptGetProperty");
extern char bcrypt_export_anchor_25 __asm__("BCryptHash");
extern char bcrypt_export_anchor_26 __asm__("BCryptHashData");
extern char bcrypt_export_anchor_27 __asm__("BCryptImportKey");
extern char bcrypt_export_anchor_28 __asm__("BCryptImportKeyPair");
extern char bcrypt_export_anchor_29 __asm__("BCryptKeyDerivation");
extern char bcrypt_export_anchor_30 __asm__("BCryptOpenAlgorithmProvider");
extern char bcrypt_export_anchor_31 __asm__("BCryptRegisterProvider");
extern char bcrypt_export_anchor_32 __asm__("BCryptRemoveContextFunction");
extern char bcrypt_export_anchor_33 __asm__("BCryptRemoveContextFunctionProvider");
extern char bcrypt_export_anchor_34 __asm__("BCryptSecretAgreement");
extern char bcrypt_export_anchor_35 __asm__("BCryptSetProperty");
extern char bcrypt_export_anchor_36 __asm__("BCryptSignHash");
extern char bcrypt_export_anchor_37 __asm__("BCryptUnregisterProvider");
extern char bcrypt_export_anchor_38 __asm__("BCryptVerifySignature");
__attribute__((used)) static const void *const bcrypt_export_anchors[] = {
    &bcrypt_export_anchor_0,
    &bcrypt_export_anchor_1,
    &bcrypt_export_anchor_2,
    &bcrypt_export_anchor_3,
    &bcrypt_export_anchor_4,
    &bcrypt_export_anchor_5,
    &bcrypt_export_anchor_6,
    &bcrypt_export_anchor_7,
    &bcrypt_export_anchor_8,
    &bcrypt_export_anchor_9,
    &bcrypt_export_anchor_10,
    &bcrypt_export_anchor_11,
    &bcrypt_export_anchor_12,
    &bcrypt_export_anchor_13,
    &bcrypt_export_anchor_14,
    &bcrypt_export_anchor_15,
    &bcrypt_export_anchor_16,
    &bcrypt_export_anchor_17,
    &bcrypt_export_anchor_18,
    &bcrypt_export_anchor_19,
    &bcrypt_export_anchor_20,
    &bcrypt_export_anchor_21,
    &bcrypt_export_anchor_22,
    &bcrypt_export_anchor_23,
    &bcrypt_export_anchor_24,
    &bcrypt_export_anchor_25,
    &bcrypt_export_anchor_26,
    &bcrypt_export_anchor_27,
    &bcrypt_export_anchor_28,
    &bcrypt_export_anchor_29,
    &bcrypt_export_anchor_30,
    &bcrypt_export_anchor_31,
    &bcrypt_export_anchor_32,
    &bcrypt_export_anchor_33,
    &bcrypt_export_anchor_34,
    &bcrypt_export_anchor_35,
    &bcrypt_export_anchor_36,
    &bcrypt_export_anchor_37,
    &bcrypt_export_anchor_38,
    0,
};
#endif
