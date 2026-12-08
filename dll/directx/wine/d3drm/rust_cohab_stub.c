/* d3drm is Rust (sdk/lib/rust/d3drm-rust); a CMake target needs one TU. */
typedef int d3drm_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char d3drm_export_anchor_0 __asm__("_D3DRMColorGetAlpha@4");
extern char d3drm_export_anchor_1 __asm__("_D3DRMColorGetBlue@4");
extern char d3drm_export_anchor_2 __asm__("_D3DRMColorGetGreen@4");
extern char d3drm_export_anchor_3 __asm__("_D3DRMColorGetRed@4");
extern char d3drm_export_anchor_4 __asm__("_D3DRMCreateColorRGB@12");
extern char d3drm_export_anchor_5 __asm__("_D3DRMCreateColorRGBA@16");
extern char d3drm_export_anchor_6 __asm__("_D3DRMMatrixFromQuaternion@8");
extern char d3drm_export_anchor_7 __asm__("_D3DRMQuaternionFromRotation@12");
extern char d3drm_export_anchor_8 __asm__("_D3DRMQuaternionMultiply@12");
extern char d3drm_export_anchor_9 __asm__("_D3DRMQuaternionSlerp@16");
extern char d3drm_export_anchor_10 __asm__("_D3DRMVectorAdd@12");
extern char d3drm_export_anchor_11 __asm__("_D3DRMVectorCrossProduct@12");
extern char d3drm_export_anchor_12 __asm__("_D3DRMVectorDotProduct@8");
extern char d3drm_export_anchor_13 __asm__("_D3DRMVectorModulus@4");
extern char d3drm_export_anchor_14 __asm__("_D3DRMVectorNormalize@4");
extern char d3drm_export_anchor_15 __asm__("_D3DRMVectorRandom@4");
extern char d3drm_export_anchor_16 __asm__("_D3DRMVectorReflect@12");
extern char d3drm_export_anchor_17 __asm__("_D3DRMVectorRotate@16");
extern char d3drm_export_anchor_18 __asm__("_D3DRMVectorScale@12");
extern char d3drm_export_anchor_19 __asm__("_D3DRMVectorSubtract@12");
extern char d3drm_export_anchor_20 __asm__("_Direct3DRMCreate@4");
extern char d3drm_export_anchor_21 __asm__("_DllCanUnloadNow@0");
extern char d3drm_export_anchor_22 __asm__("_DllGetClassObject@12");
__attribute__((used)) static const void *const d3drm_export_anchors[] = {
    &d3drm_export_anchor_0,
    &d3drm_export_anchor_1,
    &d3drm_export_anchor_2,
    &d3drm_export_anchor_3,
    &d3drm_export_anchor_4,
    &d3drm_export_anchor_5,
    &d3drm_export_anchor_6,
    &d3drm_export_anchor_7,
    &d3drm_export_anchor_8,
    &d3drm_export_anchor_9,
    &d3drm_export_anchor_10,
    &d3drm_export_anchor_11,
    &d3drm_export_anchor_12,
    &d3drm_export_anchor_13,
    &d3drm_export_anchor_14,
    &d3drm_export_anchor_15,
    &d3drm_export_anchor_16,
    &d3drm_export_anchor_17,
    &d3drm_export_anchor_18,
    &d3drm_export_anchor_19,
    &d3drm_export_anchor_20,
    &d3drm_export_anchor_21,
    &d3drm_export_anchor_22,
    0,
};
#elif defined(__x86_64__)
extern char d3drm_export_anchor_0 __asm__("D3DRMColorGetAlpha");
extern char d3drm_export_anchor_1 __asm__("D3DRMColorGetBlue");
extern char d3drm_export_anchor_2 __asm__("D3DRMColorGetGreen");
extern char d3drm_export_anchor_3 __asm__("D3DRMColorGetRed");
extern char d3drm_export_anchor_4 __asm__("D3DRMCreateColorRGB");
extern char d3drm_export_anchor_5 __asm__("D3DRMCreateColorRGBA");
extern char d3drm_export_anchor_6 __asm__("D3DRMMatrixFromQuaternion");
extern char d3drm_export_anchor_7 __asm__("D3DRMQuaternionFromRotation");
extern char d3drm_export_anchor_8 __asm__("D3DRMQuaternionMultiply");
extern char d3drm_export_anchor_9 __asm__("D3DRMQuaternionSlerp");
extern char d3drm_export_anchor_10 __asm__("D3DRMVectorAdd");
extern char d3drm_export_anchor_11 __asm__("D3DRMVectorCrossProduct");
extern char d3drm_export_anchor_12 __asm__("D3DRMVectorDotProduct");
extern char d3drm_export_anchor_13 __asm__("D3DRMVectorModulus");
extern char d3drm_export_anchor_14 __asm__("D3DRMVectorNormalize");
extern char d3drm_export_anchor_15 __asm__("D3DRMVectorRandom");
extern char d3drm_export_anchor_16 __asm__("D3DRMVectorReflect");
extern char d3drm_export_anchor_17 __asm__("D3DRMVectorRotate");
extern char d3drm_export_anchor_18 __asm__("D3DRMVectorScale");
extern char d3drm_export_anchor_19 __asm__("D3DRMVectorSubtract");
extern char d3drm_export_anchor_20 __asm__("Direct3DRMCreate");
extern char d3drm_export_anchor_21 __asm__("DllCanUnloadNow");
extern char d3drm_export_anchor_22 __asm__("DllGetClassObject");
__attribute__((used)) static const void *const d3drm_export_anchors[] = {
    &d3drm_export_anchor_0,
    &d3drm_export_anchor_1,
    &d3drm_export_anchor_2,
    &d3drm_export_anchor_3,
    &d3drm_export_anchor_4,
    &d3drm_export_anchor_5,
    &d3drm_export_anchor_6,
    &d3drm_export_anchor_7,
    &d3drm_export_anchor_8,
    &d3drm_export_anchor_9,
    &d3drm_export_anchor_10,
    &d3drm_export_anchor_11,
    &d3drm_export_anchor_12,
    &d3drm_export_anchor_13,
    &d3drm_export_anchor_14,
    &d3drm_export_anchor_15,
    &d3drm_export_anchor_16,
    &d3drm_export_anchor_17,
    &d3drm_export_anchor_18,
    &d3drm_export_anchor_19,
    &d3drm_export_anchor_20,
    &d3drm_export_anchor_21,
    &d3drm_export_anchor_22,
    0,
};
#elif defined(__aarch64__)
extern char d3drm_export_anchor_0 __asm__("D3DRMColorGetAlpha");
extern char d3drm_export_anchor_1 __asm__("D3DRMColorGetBlue");
extern char d3drm_export_anchor_2 __asm__("D3DRMColorGetGreen");
extern char d3drm_export_anchor_3 __asm__("D3DRMColorGetRed");
extern char d3drm_export_anchor_4 __asm__("D3DRMCreateColorRGB");
extern char d3drm_export_anchor_5 __asm__("D3DRMCreateColorRGBA");
extern char d3drm_export_anchor_6 __asm__("D3DRMMatrixFromQuaternion");
extern char d3drm_export_anchor_7 __asm__("D3DRMQuaternionFromRotation");
extern char d3drm_export_anchor_8 __asm__("D3DRMQuaternionMultiply");
extern char d3drm_export_anchor_9 __asm__("D3DRMQuaternionSlerp");
extern char d3drm_export_anchor_10 __asm__("D3DRMVectorAdd");
extern char d3drm_export_anchor_11 __asm__("D3DRMVectorCrossProduct");
extern char d3drm_export_anchor_12 __asm__("D3DRMVectorDotProduct");
extern char d3drm_export_anchor_13 __asm__("D3DRMVectorModulus");
extern char d3drm_export_anchor_14 __asm__("D3DRMVectorNormalize");
extern char d3drm_export_anchor_15 __asm__("D3DRMVectorRandom");
extern char d3drm_export_anchor_16 __asm__("D3DRMVectorReflect");
extern char d3drm_export_anchor_17 __asm__("D3DRMVectorRotate");
extern char d3drm_export_anchor_18 __asm__("D3DRMVectorScale");
extern char d3drm_export_anchor_19 __asm__("D3DRMVectorSubtract");
extern char d3drm_export_anchor_20 __asm__("Direct3DRMCreate");
extern char d3drm_export_anchor_21 __asm__("DllCanUnloadNow");
extern char d3drm_export_anchor_22 __asm__("DllGetClassObject");
__attribute__((used)) static const void *const d3drm_export_anchors[] = {
    &d3drm_export_anchor_0,
    &d3drm_export_anchor_1,
    &d3drm_export_anchor_2,
    &d3drm_export_anchor_3,
    &d3drm_export_anchor_4,
    &d3drm_export_anchor_5,
    &d3drm_export_anchor_6,
    &d3drm_export_anchor_7,
    &d3drm_export_anchor_8,
    &d3drm_export_anchor_9,
    &d3drm_export_anchor_10,
    &d3drm_export_anchor_11,
    &d3drm_export_anchor_12,
    &d3drm_export_anchor_13,
    &d3drm_export_anchor_14,
    &d3drm_export_anchor_15,
    &d3drm_export_anchor_16,
    &d3drm_export_anchor_17,
    &d3drm_export_anchor_18,
    &d3drm_export_anchor_19,
    &d3drm_export_anchor_20,
    &d3drm_export_anchor_21,
    &d3drm_export_anchor_22,
    0,
};
#endif
