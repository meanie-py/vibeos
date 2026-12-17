/* powrprof is Rust (sdk/lib/rust/powrprof-rust); a CMake target needs one TU. */
typedef int powrprof_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char powrprof_export_anchor_0 __asm__("_CallNtPowerInformation@20");
extern char powrprof_export_anchor_1 __asm__("_CanUserWritePwrScheme@0");
extern char powrprof_export_anchor_2 __asm__("_DeletePwrScheme@4");
extern char powrprof_export_anchor_3 __asm__("_EnumPwrSchemes@8");
extern char powrprof_export_anchor_4 __asm__("_GetActivePwrScheme@4");
extern char powrprof_export_anchor_5 __asm__("_GetCurrentPowerPolicies@8");
extern char powrprof_export_anchor_6 __asm__("_GetPwrCapabilities@4");
extern char powrprof_export_anchor_7 __asm__("_GetPwrDiskSpindownRange@8");
extern char powrprof_export_anchor_8 __asm__("_IsAdminOverrideActive@4");
extern char powrprof_export_anchor_9 __asm__("_IsPwrHibernateAllowed@0");
extern char powrprof_export_anchor_10 __asm__("_IsPwrShutdownAllowed@0");
extern char powrprof_export_anchor_11 __asm__("_IsPwrSuspendAllowed@0");
extern char powrprof_export_anchor_12 __asm__("_PowerDeterminePlatformRole@0");
extern char powrprof_export_anchor_13 __asm__("_PowerDeterminePlatformRoleEx@4");
extern char powrprof_export_anchor_14 __asm__("_PowerEnumerate@28");
extern char powrprof_export_anchor_15 __asm__("_PowerGetActiveScheme@8");
extern char powrprof_export_anchor_16 __asm__("_PowerReadACValue@28");
extern char powrprof_export_anchor_17 __asm__("_PowerReadACValueIndex@20");
extern char powrprof_export_anchor_18 __asm__("_PowerReadDCValue@28");
extern char powrprof_export_anchor_19 __asm__("_PowerReadDCValueIndex@20");
extern char powrprof_export_anchor_20 __asm__("_PowerReadFriendlyName@24");
extern char powrprof_export_anchor_21 __asm__("_PowerRegisterSuspendResumeNotification@12");
extern char powrprof_export_anchor_22 __asm__("_PowerSetActiveScheme@8");
extern char powrprof_export_anchor_23 __asm__("_PowerSettingRegisterNotification@16");
extern char powrprof_export_anchor_24 __asm__("_PowerSettingUnregisterNotification@4");
extern char powrprof_export_anchor_25 __asm__("_PowerUnregisterSuspendResumeNotification@4");
extern char powrprof_export_anchor_26 __asm__("_PowerWriteACValueIndex@20");
extern char powrprof_export_anchor_27 __asm__("_PowerWriteDCValueIndex@20");
extern char powrprof_export_anchor_28 __asm__("_ReadGlobalPwrPolicy@4");
extern char powrprof_export_anchor_29 __asm__("_ReadProcessorPwrScheme@8");
extern char powrprof_export_anchor_30 __asm__("_ReadPwrScheme@8");
extern char powrprof_export_anchor_31 __asm__("_SetActivePwrScheme@12");
extern char powrprof_export_anchor_32 __asm__("_SetSuspendState@12");
extern char powrprof_export_anchor_33 __asm__("_ValidatePowerPolicies@8");
extern char powrprof_export_anchor_34 __asm__("_WriteGlobalPwrPolicy@4");
extern char powrprof_export_anchor_35 __asm__("_WriteProcessorPwrScheme@8");
extern char powrprof_export_anchor_36 __asm__("_WritePwrScheme@16");
__attribute__((used)) static const void *const powrprof_export_anchors[] = {
    &powrprof_export_anchor_0,
    &powrprof_export_anchor_1,
    &powrprof_export_anchor_2,
    &powrprof_export_anchor_3,
    &powrprof_export_anchor_4,
    &powrprof_export_anchor_5,
    &powrprof_export_anchor_6,
    &powrprof_export_anchor_7,
    &powrprof_export_anchor_8,
    &powrprof_export_anchor_9,
    &powrprof_export_anchor_10,
    &powrprof_export_anchor_11,
    &powrprof_export_anchor_12,
    &powrprof_export_anchor_13,
    &powrprof_export_anchor_14,
    &powrprof_export_anchor_15,
    &powrprof_export_anchor_16,
    &powrprof_export_anchor_17,
    &powrprof_export_anchor_18,
    &powrprof_export_anchor_19,
    &powrprof_export_anchor_20,
    &powrprof_export_anchor_21,
    &powrprof_export_anchor_22,
    &powrprof_export_anchor_23,
    &powrprof_export_anchor_24,
    &powrprof_export_anchor_25,
    &powrprof_export_anchor_26,
    &powrprof_export_anchor_27,
    &powrprof_export_anchor_28,
    &powrprof_export_anchor_29,
    &powrprof_export_anchor_30,
    &powrprof_export_anchor_31,
    &powrprof_export_anchor_32,
    &powrprof_export_anchor_33,
    &powrprof_export_anchor_34,
    &powrprof_export_anchor_35,
    &powrprof_export_anchor_36,
    0,
};
#elif defined(__x86_64__)
extern char powrprof_export_anchor_0 __asm__("CallNtPowerInformation");
extern char powrprof_export_anchor_1 __asm__("CanUserWritePwrScheme");
extern char powrprof_export_anchor_2 __asm__("DeletePwrScheme");
extern char powrprof_export_anchor_3 __asm__("EnumPwrSchemes");
extern char powrprof_export_anchor_4 __asm__("GetActivePwrScheme");
extern char powrprof_export_anchor_5 __asm__("GetCurrentPowerPolicies");
extern char powrprof_export_anchor_6 __asm__("GetPwrCapabilities");
extern char powrprof_export_anchor_7 __asm__("GetPwrDiskSpindownRange");
extern char powrprof_export_anchor_8 __asm__("IsAdminOverrideActive");
extern char powrprof_export_anchor_9 __asm__("IsPwrHibernateAllowed");
extern char powrprof_export_anchor_10 __asm__("IsPwrShutdownAllowed");
extern char powrprof_export_anchor_11 __asm__("IsPwrSuspendAllowed");
extern char powrprof_export_anchor_12 __asm__("PowerDeterminePlatformRole");
extern char powrprof_export_anchor_13 __asm__("PowerDeterminePlatformRoleEx");
extern char powrprof_export_anchor_14 __asm__("PowerEnumerate");
extern char powrprof_export_anchor_15 __asm__("PowerGetActiveScheme");
extern char powrprof_export_anchor_16 __asm__("PowerReadACValue");
extern char powrprof_export_anchor_17 __asm__("PowerReadACValueIndex");
extern char powrprof_export_anchor_18 __asm__("PowerReadDCValue");
extern char powrprof_export_anchor_19 __asm__("PowerReadDCValueIndex");
extern char powrprof_export_anchor_20 __asm__("PowerReadFriendlyName");
extern char powrprof_export_anchor_21 __asm__("PowerRegisterSuspendResumeNotification");
extern char powrprof_export_anchor_22 __asm__("PowerSetActiveScheme");
extern char powrprof_export_anchor_23 __asm__("PowerSettingRegisterNotification");
extern char powrprof_export_anchor_24 __asm__("PowerSettingUnregisterNotification");
extern char powrprof_export_anchor_25 __asm__("PowerUnregisterSuspendResumeNotification");
extern char powrprof_export_anchor_26 __asm__("PowerWriteACValueIndex");
extern char powrprof_export_anchor_27 __asm__("PowerWriteDCValueIndex");
extern char powrprof_export_anchor_28 __asm__("ReadGlobalPwrPolicy");
extern char powrprof_export_anchor_29 __asm__("ReadProcessorPwrScheme");
extern char powrprof_export_anchor_30 __asm__("ReadPwrScheme");
extern char powrprof_export_anchor_31 __asm__("SetActivePwrScheme");
extern char powrprof_export_anchor_32 __asm__("SetSuspendState");
extern char powrprof_export_anchor_33 __asm__("ValidatePowerPolicies");
extern char powrprof_export_anchor_34 __asm__("WriteGlobalPwrPolicy");
extern char powrprof_export_anchor_35 __asm__("WriteProcessorPwrScheme");
extern char powrprof_export_anchor_36 __asm__("WritePwrScheme");
__attribute__((used)) static const void *const powrprof_export_anchors[] = {
    &powrprof_export_anchor_0,
    &powrprof_export_anchor_1,
    &powrprof_export_anchor_2,
    &powrprof_export_anchor_3,
    &powrprof_export_anchor_4,
    &powrprof_export_anchor_5,
    &powrprof_export_anchor_6,
    &powrprof_export_anchor_7,
    &powrprof_export_anchor_8,
    &powrprof_export_anchor_9,
    &powrprof_export_anchor_10,
    &powrprof_export_anchor_11,
    &powrprof_export_anchor_12,
    &powrprof_export_anchor_13,
    &powrprof_export_anchor_14,
    &powrprof_export_anchor_15,
    &powrprof_export_anchor_16,
    &powrprof_export_anchor_17,
    &powrprof_export_anchor_18,
    &powrprof_export_anchor_19,
    &powrprof_export_anchor_20,
    &powrprof_export_anchor_21,
    &powrprof_export_anchor_22,
    &powrprof_export_anchor_23,
    &powrprof_export_anchor_24,
    &powrprof_export_anchor_25,
    &powrprof_export_anchor_26,
    &powrprof_export_anchor_27,
    &powrprof_export_anchor_28,
    &powrprof_export_anchor_29,
    &powrprof_export_anchor_30,
    &powrprof_export_anchor_31,
    &powrprof_export_anchor_32,
    &powrprof_export_anchor_33,
    &powrprof_export_anchor_34,
    &powrprof_export_anchor_35,
    &powrprof_export_anchor_36,
    0,
};
#elif defined(__aarch64__)
extern char powrprof_export_anchor_0 __asm__("CallNtPowerInformation");
extern char powrprof_export_anchor_1 __asm__("CanUserWritePwrScheme");
extern char powrprof_export_anchor_2 __asm__("DeletePwrScheme");
extern char powrprof_export_anchor_3 __asm__("EnumPwrSchemes");
extern char powrprof_export_anchor_4 __asm__("GetActivePwrScheme");
extern char powrprof_export_anchor_5 __asm__("GetCurrentPowerPolicies");
extern char powrprof_export_anchor_6 __asm__("GetPwrCapabilities");
extern char powrprof_export_anchor_7 __asm__("GetPwrDiskSpindownRange");
extern char powrprof_export_anchor_8 __asm__("IsAdminOverrideActive");
extern char powrprof_export_anchor_9 __asm__("IsPwrHibernateAllowed");
extern char powrprof_export_anchor_10 __asm__("IsPwrShutdownAllowed");
extern char powrprof_export_anchor_11 __asm__("IsPwrSuspendAllowed");
extern char powrprof_export_anchor_12 __asm__("PowerDeterminePlatformRole");
extern char powrprof_export_anchor_13 __asm__("PowerDeterminePlatformRoleEx");
extern char powrprof_export_anchor_14 __asm__("PowerEnumerate");
extern char powrprof_export_anchor_15 __asm__("PowerGetActiveScheme");
extern char powrprof_export_anchor_16 __asm__("PowerReadACValue");
extern char powrprof_export_anchor_17 __asm__("PowerReadACValueIndex");
extern char powrprof_export_anchor_18 __asm__("PowerReadDCValue");
extern char powrprof_export_anchor_19 __asm__("PowerReadDCValueIndex");
extern char powrprof_export_anchor_20 __asm__("PowerReadFriendlyName");
extern char powrprof_export_anchor_21 __asm__("PowerRegisterSuspendResumeNotification");
extern char powrprof_export_anchor_22 __asm__("PowerSetActiveScheme");
extern char powrprof_export_anchor_23 __asm__("PowerSettingRegisterNotification");
extern char powrprof_export_anchor_24 __asm__("PowerSettingUnregisterNotification");
extern char powrprof_export_anchor_25 __asm__("PowerUnregisterSuspendResumeNotification");
extern char powrprof_export_anchor_26 __asm__("PowerWriteACValueIndex");
extern char powrprof_export_anchor_27 __asm__("PowerWriteDCValueIndex");
extern char powrprof_export_anchor_28 __asm__("ReadGlobalPwrPolicy");
extern char powrprof_export_anchor_29 __asm__("ReadProcessorPwrScheme");
extern char powrprof_export_anchor_30 __asm__("ReadPwrScheme");
extern char powrprof_export_anchor_31 __asm__("SetActivePwrScheme");
extern char powrprof_export_anchor_32 __asm__("SetSuspendState");
extern char powrprof_export_anchor_33 __asm__("ValidatePowerPolicies");
extern char powrprof_export_anchor_34 __asm__("WriteGlobalPwrPolicy");
extern char powrprof_export_anchor_35 __asm__("WriteProcessorPwrScheme");
extern char powrprof_export_anchor_36 __asm__("WritePwrScheme");
__attribute__((used)) static const void *const powrprof_export_anchors[] = {
    &powrprof_export_anchor_0,
    &powrprof_export_anchor_1,
    &powrprof_export_anchor_2,
    &powrprof_export_anchor_3,
    &powrprof_export_anchor_4,
    &powrprof_export_anchor_5,
    &powrprof_export_anchor_6,
    &powrprof_export_anchor_7,
    &powrprof_export_anchor_8,
    &powrprof_export_anchor_9,
    &powrprof_export_anchor_10,
    &powrprof_export_anchor_11,
    &powrprof_export_anchor_12,
    &powrprof_export_anchor_13,
    &powrprof_export_anchor_14,
    &powrprof_export_anchor_15,
    &powrprof_export_anchor_16,
    &powrprof_export_anchor_17,
    &powrprof_export_anchor_18,
    &powrprof_export_anchor_19,
    &powrprof_export_anchor_20,
    &powrprof_export_anchor_21,
    &powrprof_export_anchor_22,
    &powrprof_export_anchor_23,
    &powrprof_export_anchor_24,
    &powrprof_export_anchor_25,
    &powrprof_export_anchor_26,
    &powrprof_export_anchor_27,
    &powrprof_export_anchor_28,
    &powrprof_export_anchor_29,
    &powrprof_export_anchor_30,
    &powrprof_export_anchor_31,
    &powrprof_export_anchor_32,
    &powrprof_export_anchor_33,
    &powrprof_export_anchor_34,
    &powrprof_export_anchor_35,
    &powrprof_export_anchor_36,
    0,
};
#endif
