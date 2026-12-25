/* winhttp is Rust (sdk/lib/rust/winhttp-rust); a CMake target needs one TU. */
typedef int winhttp_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char winhttp_export_anchor_0 __asm__("_DllCanUnloadNow@0");
extern char winhttp_export_anchor_1 __asm__("_DllGetClassObject@12");
extern char winhttp_export_anchor_2 __asm__("_DllRegisterServer@0");
extern char winhttp_export_anchor_3 __asm__("_DllUnregisterServer@0");
extern char winhttp_export_anchor_4 __asm__("_WinHttpAddRequestHeaders@16");
extern char winhttp_export_anchor_5 __asm__("_WinHttpCheckPlatform@0");
extern char winhttp_export_anchor_6 __asm__("_WinHttpCloseHandle@4");
extern char winhttp_export_anchor_7 __asm__("_WinHttpConnect@16");
extern char winhttp_export_anchor_8 __asm__("_WinHttpCrackUrl@16");
extern char winhttp_export_anchor_9 __asm__("_WinHttpCreateProxyResolver@8");
extern char winhttp_export_anchor_10 __asm__("_WinHttpCreateUrl@16");
extern char winhttp_export_anchor_11 __asm__("_WinHttpDetectAutoProxyConfigUrl@8");
extern char winhttp_export_anchor_12 __asm__("_WinHttpFreeProxyResult@4");
extern char winhttp_export_anchor_13 __asm__("_WinHttpGetDefaultProxyConfiguration@4");
extern char winhttp_export_anchor_14 __asm__("_WinHttpGetIEProxyConfigForCurrentUser@4");
extern char winhttp_export_anchor_15 __asm__("_WinHttpGetProxyForUrl@16");
extern char winhttp_export_anchor_16 __asm__("_WinHttpGetProxyForUrlEx@16");
extern char winhttp_export_anchor_17 __asm__("_WinHttpGetProxyResult@8");
extern char winhttp_export_anchor_18 __asm__("_WinHttpOpen@20");
extern char winhttp_export_anchor_19 __asm__("_WinHttpOpenRequest@28");
extern char winhttp_export_anchor_20 __asm__("_WinHttpQueryAuthSchemes@16");
extern char winhttp_export_anchor_21 __asm__("_WinHttpQueryDataAvailable@8");
extern char winhttp_export_anchor_22 __asm__("_WinHttpQueryHeaders@24");
extern char winhttp_export_anchor_23 __asm__("_WinHttpQueryOption@16");
extern char winhttp_export_anchor_24 __asm__("_WinHttpReadData@16");
extern char winhttp_export_anchor_25 __asm__("_WinHttpReceiveResponse@8");
extern char winhttp_export_anchor_26 __asm__("_WinHttpSendRequest@28");
extern char winhttp_export_anchor_27 __asm__("_WinHttpSetCredentials@24");
extern char winhttp_export_anchor_28 __asm__("_WinHttpSetDefaultProxyConfiguration@4");
extern char winhttp_export_anchor_29 __asm__("_WinHttpSetOption@16");
extern char winhttp_export_anchor_30 __asm__("_WinHttpSetStatusCallback@16");
extern char winhttp_export_anchor_31 __asm__("_WinHttpSetTimeouts@20");
extern char winhttp_export_anchor_32 __asm__("_WinHttpTimeFromSystemTime@8");
extern char winhttp_export_anchor_33 __asm__("_WinHttpTimeToSystemTime@8");
extern char winhttp_export_anchor_34 __asm__("_WinHttpWriteData@16");
__attribute__((used)) static const void *const winhttp_export_anchors[] = {
    &winhttp_export_anchor_0,
    &winhttp_export_anchor_1,
    &winhttp_export_anchor_2,
    &winhttp_export_anchor_3,
    &winhttp_export_anchor_4,
    &winhttp_export_anchor_5,
    &winhttp_export_anchor_6,
    &winhttp_export_anchor_7,
    &winhttp_export_anchor_8,
    &winhttp_export_anchor_9,
    &winhttp_export_anchor_10,
    &winhttp_export_anchor_11,
    &winhttp_export_anchor_12,
    &winhttp_export_anchor_13,
    &winhttp_export_anchor_14,
    &winhttp_export_anchor_15,
    &winhttp_export_anchor_16,
    &winhttp_export_anchor_17,
    &winhttp_export_anchor_18,
    &winhttp_export_anchor_19,
    &winhttp_export_anchor_20,
    &winhttp_export_anchor_21,
    &winhttp_export_anchor_22,
    &winhttp_export_anchor_23,
    &winhttp_export_anchor_24,
    &winhttp_export_anchor_25,
    &winhttp_export_anchor_26,
    &winhttp_export_anchor_27,
    &winhttp_export_anchor_28,
    &winhttp_export_anchor_29,
    &winhttp_export_anchor_30,
    &winhttp_export_anchor_31,
    &winhttp_export_anchor_32,
    &winhttp_export_anchor_33,
    &winhttp_export_anchor_34,
    0,
};
#elif defined(__x86_64__)
extern char winhttp_export_anchor_0 __asm__("DllCanUnloadNow");
extern char winhttp_export_anchor_1 __asm__("DllGetClassObject");
extern char winhttp_export_anchor_2 __asm__("DllRegisterServer");
extern char winhttp_export_anchor_3 __asm__("DllUnregisterServer");
extern char winhttp_export_anchor_4 __asm__("WinHttpAddRequestHeaders");
extern char winhttp_export_anchor_5 __asm__("WinHttpCheckPlatform");
extern char winhttp_export_anchor_6 __asm__("WinHttpCloseHandle");
extern char winhttp_export_anchor_7 __asm__("WinHttpConnect");
extern char winhttp_export_anchor_8 __asm__("WinHttpCrackUrl");
extern char winhttp_export_anchor_9 __asm__("WinHttpCreateProxyResolver");
extern char winhttp_export_anchor_10 __asm__("WinHttpCreateUrl");
extern char winhttp_export_anchor_11 __asm__("WinHttpDetectAutoProxyConfigUrl");
extern char winhttp_export_anchor_12 __asm__("WinHttpFreeProxyResult");
extern char winhttp_export_anchor_13 __asm__("WinHttpGetDefaultProxyConfiguration");
extern char winhttp_export_anchor_14 __asm__("WinHttpGetIEProxyConfigForCurrentUser");
extern char winhttp_export_anchor_15 __asm__("WinHttpGetProxyForUrl");
extern char winhttp_export_anchor_16 __asm__("WinHttpGetProxyForUrlEx");
extern char winhttp_export_anchor_17 __asm__("WinHttpGetProxyResult");
extern char winhttp_export_anchor_18 __asm__("WinHttpOpen");
extern char winhttp_export_anchor_19 __asm__("WinHttpOpenRequest");
extern char winhttp_export_anchor_20 __asm__("WinHttpQueryAuthSchemes");
extern char winhttp_export_anchor_21 __asm__("WinHttpQueryDataAvailable");
extern char winhttp_export_anchor_22 __asm__("WinHttpQueryHeaders");
extern char winhttp_export_anchor_23 __asm__("WinHttpQueryOption");
extern char winhttp_export_anchor_24 __asm__("WinHttpReadData");
extern char winhttp_export_anchor_25 __asm__("WinHttpReceiveResponse");
extern char winhttp_export_anchor_26 __asm__("WinHttpSendRequest");
extern char winhttp_export_anchor_27 __asm__("WinHttpSetCredentials");
extern char winhttp_export_anchor_28 __asm__("WinHttpSetDefaultProxyConfiguration");
extern char winhttp_export_anchor_29 __asm__("WinHttpSetOption");
extern char winhttp_export_anchor_30 __asm__("WinHttpSetStatusCallback");
extern char winhttp_export_anchor_31 __asm__("WinHttpSetTimeouts");
extern char winhttp_export_anchor_32 __asm__("WinHttpTimeFromSystemTime");
extern char winhttp_export_anchor_33 __asm__("WinHttpTimeToSystemTime");
extern char winhttp_export_anchor_34 __asm__("WinHttpWriteData");
__attribute__((used)) static const void *const winhttp_export_anchors[] = {
    &winhttp_export_anchor_0,
    &winhttp_export_anchor_1,
    &winhttp_export_anchor_2,
    &winhttp_export_anchor_3,
    &winhttp_export_anchor_4,
    &winhttp_export_anchor_5,
    &winhttp_export_anchor_6,
    &winhttp_export_anchor_7,
    &winhttp_export_anchor_8,
    &winhttp_export_anchor_9,
    &winhttp_export_anchor_10,
    &winhttp_export_anchor_11,
    &winhttp_export_anchor_12,
    &winhttp_export_anchor_13,
    &winhttp_export_anchor_14,
    &winhttp_export_anchor_15,
    &winhttp_export_anchor_16,
    &winhttp_export_anchor_17,
    &winhttp_export_anchor_18,
    &winhttp_export_anchor_19,
    &winhttp_export_anchor_20,
    &winhttp_export_anchor_21,
    &winhttp_export_anchor_22,
    &winhttp_export_anchor_23,
    &winhttp_export_anchor_24,
    &winhttp_export_anchor_25,
    &winhttp_export_anchor_26,
    &winhttp_export_anchor_27,
    &winhttp_export_anchor_28,
    &winhttp_export_anchor_29,
    &winhttp_export_anchor_30,
    &winhttp_export_anchor_31,
    &winhttp_export_anchor_32,
    &winhttp_export_anchor_33,
    &winhttp_export_anchor_34,
    0,
};
#elif defined(__aarch64__)
extern char winhttp_export_anchor_0 __asm__("DllCanUnloadNow");
extern char winhttp_export_anchor_1 __asm__("DllGetClassObject");
extern char winhttp_export_anchor_2 __asm__("DllRegisterServer");
extern char winhttp_export_anchor_3 __asm__("DllUnregisterServer");
extern char winhttp_export_anchor_4 __asm__("WinHttpAddRequestHeaders");
extern char winhttp_export_anchor_5 __asm__("WinHttpCheckPlatform");
extern char winhttp_export_anchor_6 __asm__("WinHttpCloseHandle");
extern char winhttp_export_anchor_7 __asm__("WinHttpConnect");
extern char winhttp_export_anchor_8 __asm__("WinHttpCrackUrl");
extern char winhttp_export_anchor_9 __asm__("WinHttpCreateProxyResolver");
extern char winhttp_export_anchor_10 __asm__("WinHttpCreateUrl");
extern char winhttp_export_anchor_11 __asm__("WinHttpDetectAutoProxyConfigUrl");
extern char winhttp_export_anchor_12 __asm__("WinHttpFreeProxyResult");
extern char winhttp_export_anchor_13 __asm__("WinHttpGetDefaultProxyConfiguration");
extern char winhttp_export_anchor_14 __asm__("WinHttpGetIEProxyConfigForCurrentUser");
extern char winhttp_export_anchor_15 __asm__("WinHttpGetProxyForUrl");
extern char winhttp_export_anchor_16 __asm__("WinHttpGetProxyForUrlEx");
extern char winhttp_export_anchor_17 __asm__("WinHttpGetProxyResult");
extern char winhttp_export_anchor_18 __asm__("WinHttpOpen");
extern char winhttp_export_anchor_19 __asm__("WinHttpOpenRequest");
extern char winhttp_export_anchor_20 __asm__("WinHttpQueryAuthSchemes");
extern char winhttp_export_anchor_21 __asm__("WinHttpQueryDataAvailable");
extern char winhttp_export_anchor_22 __asm__("WinHttpQueryHeaders");
extern char winhttp_export_anchor_23 __asm__("WinHttpQueryOption");
extern char winhttp_export_anchor_24 __asm__("WinHttpReadData");
extern char winhttp_export_anchor_25 __asm__("WinHttpReceiveResponse");
extern char winhttp_export_anchor_26 __asm__("WinHttpSendRequest");
extern char winhttp_export_anchor_27 __asm__("WinHttpSetCredentials");
extern char winhttp_export_anchor_28 __asm__("WinHttpSetDefaultProxyConfiguration");
extern char winhttp_export_anchor_29 __asm__("WinHttpSetOption");
extern char winhttp_export_anchor_30 __asm__("WinHttpSetStatusCallback");
extern char winhttp_export_anchor_31 __asm__("WinHttpSetTimeouts");
extern char winhttp_export_anchor_32 __asm__("WinHttpTimeFromSystemTime");
extern char winhttp_export_anchor_33 __asm__("WinHttpTimeToSystemTime");
extern char winhttp_export_anchor_34 __asm__("WinHttpWriteData");
__attribute__((used)) static const void *const winhttp_export_anchors[] = {
    &winhttp_export_anchor_0,
    &winhttp_export_anchor_1,
    &winhttp_export_anchor_2,
    &winhttp_export_anchor_3,
    &winhttp_export_anchor_4,
    &winhttp_export_anchor_5,
    &winhttp_export_anchor_6,
    &winhttp_export_anchor_7,
    &winhttp_export_anchor_8,
    &winhttp_export_anchor_9,
    &winhttp_export_anchor_10,
    &winhttp_export_anchor_11,
    &winhttp_export_anchor_12,
    &winhttp_export_anchor_13,
    &winhttp_export_anchor_14,
    &winhttp_export_anchor_15,
    &winhttp_export_anchor_16,
    &winhttp_export_anchor_17,
    &winhttp_export_anchor_18,
    &winhttp_export_anchor_19,
    &winhttp_export_anchor_20,
    &winhttp_export_anchor_21,
    &winhttp_export_anchor_22,
    &winhttp_export_anchor_23,
    &winhttp_export_anchor_24,
    &winhttp_export_anchor_25,
    &winhttp_export_anchor_26,
    &winhttp_export_anchor_27,
    &winhttp_export_anchor_28,
    &winhttp_export_anchor_29,
    &winhttp_export_anchor_30,
    &winhttp_export_anchor_31,
    &winhttp_export_anchor_32,
    &winhttp_export_anchor_33,
    &winhttp_export_anchor_34,
    0,
};
#endif
