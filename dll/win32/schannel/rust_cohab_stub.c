/* schannel is Rust (sdk/lib/rust/schannel-rust); a CMake target needs one TU. */
typedef int schannel_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char schannel_export_anchor_0 __asm__("_SpLsaModeInitialize@16");
extern char schannel_export_anchor_1 __asm__("_SpUserModeInitialize@16");
extern char schannel_export_anchor_2 __asm__("_SslEmptyCacheA@8");
extern char schannel_export_anchor_3 __asm__("_SslEmptyCacheW@8");
extern char schannel_export_anchor_4 __asm__("_schan_AcceptSecurityContext@36");
extern char schannel_export_anchor_5 __asm__("_schan_AcquireCredentialsHandleA@36");
extern char schannel_export_anchor_6 __asm__("_schan_AcquireCredentialsHandleW@36");
extern char schannel_export_anchor_7 __asm__("_schan_ApplyControlToken@8");
extern char schannel_export_anchor_8 __asm__("_schan_CompleteAuthToken@8");
extern char schannel_export_anchor_9 __asm__("_schan_DeleteSecurityContext@4");
extern char schannel_export_anchor_10 __asm__("_schan_EnumerateSecurityPackagesA@8");
extern char schannel_export_anchor_11 __asm__("_schan_EnumerateSecurityPackagesW@8");
extern char schannel_export_anchor_12 __asm__("_schan_FreeContextBuffer@4");
extern char schannel_export_anchor_13 __asm__("_schan_FreeCredentialsHandle@4");
extern char schannel_export_anchor_14 __asm__("_schan_ImpersonateSecurityContext@4");
extern char schannel_export_anchor_15 __asm__("_schan_InitSecurityInterfaceA@0");
extern char schannel_export_anchor_16 __asm__("_schan_InitSecurityInterfaceW@0");
extern char schannel_export_anchor_17 __asm__("_schan_InitializeSecurityContextA@48");
extern char schannel_export_anchor_18 __asm__("_schan_InitializeSecurityContextW@48");
__attribute__((used)) static const void *const schannel_export_anchors[] = {
    &schannel_export_anchor_0,
    &schannel_export_anchor_1,
    &schannel_export_anchor_2,
    &schannel_export_anchor_3,
    &schannel_export_anchor_4,
    &schannel_export_anchor_5,
    &schannel_export_anchor_6,
    &schannel_export_anchor_7,
    &schannel_export_anchor_8,
    &schannel_export_anchor_9,
    &schannel_export_anchor_10,
    &schannel_export_anchor_11,
    &schannel_export_anchor_12,
    &schannel_export_anchor_13,
    &schannel_export_anchor_14,
    &schannel_export_anchor_15,
    &schannel_export_anchor_16,
    &schannel_export_anchor_17,
    &schannel_export_anchor_18,
    0,
};
#elif defined(__x86_64__)
extern char schannel_export_anchor_0 __asm__("SpLsaModeInitialize");
extern char schannel_export_anchor_1 __asm__("SpUserModeInitialize");
extern char schannel_export_anchor_2 __asm__("SslEmptyCacheA");
extern char schannel_export_anchor_3 __asm__("SslEmptyCacheW");
extern char schannel_export_anchor_4 __asm__("schan_AcceptSecurityContext");
extern char schannel_export_anchor_5 __asm__("schan_AcquireCredentialsHandleA");
extern char schannel_export_anchor_6 __asm__("schan_AcquireCredentialsHandleW");
extern char schannel_export_anchor_7 __asm__("schan_ApplyControlToken");
extern char schannel_export_anchor_8 __asm__("schan_CompleteAuthToken");
extern char schannel_export_anchor_9 __asm__("schan_DeleteSecurityContext");
extern char schannel_export_anchor_10 __asm__("schan_EnumerateSecurityPackagesA");
extern char schannel_export_anchor_11 __asm__("schan_EnumerateSecurityPackagesW");
extern char schannel_export_anchor_12 __asm__("schan_FreeContextBuffer");
extern char schannel_export_anchor_13 __asm__("schan_FreeCredentialsHandle");
extern char schannel_export_anchor_14 __asm__("schan_ImpersonateSecurityContext");
extern char schannel_export_anchor_15 __asm__("schan_InitSecurityInterfaceA");
extern char schannel_export_anchor_16 __asm__("schan_InitSecurityInterfaceW");
extern char schannel_export_anchor_17 __asm__("schan_InitializeSecurityContextA");
extern char schannel_export_anchor_18 __asm__("schan_InitializeSecurityContextW");
__attribute__((used)) static const void *const schannel_export_anchors[] = {
    &schannel_export_anchor_0,
    &schannel_export_anchor_1,
    &schannel_export_anchor_2,
    &schannel_export_anchor_3,
    &schannel_export_anchor_4,
    &schannel_export_anchor_5,
    &schannel_export_anchor_6,
    &schannel_export_anchor_7,
    &schannel_export_anchor_8,
    &schannel_export_anchor_9,
    &schannel_export_anchor_10,
    &schannel_export_anchor_11,
    &schannel_export_anchor_12,
    &schannel_export_anchor_13,
    &schannel_export_anchor_14,
    &schannel_export_anchor_15,
    &schannel_export_anchor_16,
    &schannel_export_anchor_17,
    &schannel_export_anchor_18,
    0,
};
#elif defined(__aarch64__)
extern char schannel_export_anchor_0 __asm__("SpLsaModeInitialize");
extern char schannel_export_anchor_1 __asm__("SpUserModeInitialize");
extern char schannel_export_anchor_2 __asm__("SslEmptyCacheA");
extern char schannel_export_anchor_3 __asm__("SslEmptyCacheW");
extern char schannel_export_anchor_4 __asm__("schan_AcceptSecurityContext");
extern char schannel_export_anchor_5 __asm__("schan_AcquireCredentialsHandleA");
extern char schannel_export_anchor_6 __asm__("schan_AcquireCredentialsHandleW");
extern char schannel_export_anchor_7 __asm__("schan_ApplyControlToken");
extern char schannel_export_anchor_8 __asm__("schan_CompleteAuthToken");
extern char schannel_export_anchor_9 __asm__("schan_DeleteSecurityContext");
extern char schannel_export_anchor_10 __asm__("schan_EnumerateSecurityPackagesA");
extern char schannel_export_anchor_11 __asm__("schan_EnumerateSecurityPackagesW");
extern char schannel_export_anchor_12 __asm__("schan_FreeContextBuffer");
extern char schannel_export_anchor_13 __asm__("schan_FreeCredentialsHandle");
extern char schannel_export_anchor_14 __asm__("schan_ImpersonateSecurityContext");
extern char schannel_export_anchor_15 __asm__("schan_InitSecurityInterfaceA");
extern char schannel_export_anchor_16 __asm__("schan_InitSecurityInterfaceW");
extern char schannel_export_anchor_17 __asm__("schan_InitializeSecurityContextA");
extern char schannel_export_anchor_18 __asm__("schan_InitializeSecurityContextW");
__attribute__((used)) static const void *const schannel_export_anchors[] = {
    &schannel_export_anchor_0,
    &schannel_export_anchor_1,
    &schannel_export_anchor_2,
    &schannel_export_anchor_3,
    &schannel_export_anchor_4,
    &schannel_export_anchor_5,
    &schannel_export_anchor_6,
    &schannel_export_anchor_7,
    &schannel_export_anchor_8,
    &schannel_export_anchor_9,
    &schannel_export_anchor_10,
    &schannel_export_anchor_11,
    &schannel_export_anchor_12,
    &schannel_export_anchor_13,
    &schannel_export_anchor_14,
    &schannel_export_anchor_15,
    &schannel_export_anchor_16,
    &schannel_export_anchor_17,
    &schannel_export_anchor_18,
    0,
};
#endif
