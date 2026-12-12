/* dxva2 is Rust (sdk/lib/rust/dxva2-rust); a CMake target needs one TU. */
typedef int dxva2_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char dxva2_export_anchor_0 __asm__("_CapabilitiesRequestAndCapabilitiesReply@12");
extern char dxva2_export_anchor_1 __asm__("_DXVA2CreateDirect3DDeviceManager9@8");
extern char dxva2_export_anchor_2 __asm__("_DXVA2CreateVideoService@12");
extern char dxva2_export_anchor_3 __asm__("_DXVAHD_CreateDevice@20");
extern char dxva2_export_anchor_4 __asm__("_DegaussMonitor@4");
extern char dxva2_export_anchor_5 __asm__("_DestroyPhysicalMonitor@4");
extern char dxva2_export_anchor_6 __asm__("_DestroyPhysicalMonitors@8");
extern char dxva2_export_anchor_7 __asm__("_GetCapabilitiesStringLength@8");
extern char dxva2_export_anchor_8 __asm__("_GetMonitorBrightness@16");
extern char dxva2_export_anchor_9 __asm__("_GetMonitorCapabilities@12");
extern char dxva2_export_anchor_10 __asm__("_GetMonitorColorTemperature@8");
extern char dxva2_export_anchor_11 __asm__("_GetMonitorContrast@16");
extern char dxva2_export_anchor_12 __asm__("_GetMonitorDisplayAreaPosition@20");
extern char dxva2_export_anchor_13 __asm__("_GetMonitorDisplayAreaSize@20");
extern char dxva2_export_anchor_14 __asm__("_GetMonitorRedGreenOrBlueDrive@20");
extern char dxva2_export_anchor_15 __asm__("_GetMonitorRedGreenOrBlueGain@20");
extern char dxva2_export_anchor_16 __asm__("_GetMonitorTechnologyType@8");
extern char dxva2_export_anchor_17 __asm__("_GetNumberOfPhysicalMonitorsFromHMONITOR@8");
extern char dxva2_export_anchor_18 __asm__("_GetNumberOfPhysicalMonitorsFromIDirect3DDevice9@8");
extern char dxva2_export_anchor_19 __asm__("_GetPhysicalMonitorsFromHMONITOR@12");
extern char dxva2_export_anchor_20 __asm__("_GetPhysicalMonitorsFromIDirect3DDevice9@12");
extern char dxva2_export_anchor_21 __asm__("_GetTimingReport@8");
extern char dxva2_export_anchor_22 __asm__("_GetVCPFeatureAndVCPFeatureReply@20");
extern char dxva2_export_anchor_23 __asm__("_OPMGetVideoOutputsFromHMONITOR@16");
extern char dxva2_export_anchor_24 __asm__("_OPMGetVideoOutputsFromIDirect3DDevice9Object@16");
extern char dxva2_export_anchor_25 __asm__("_RestoreMonitorFactoryColorDefaults@4");
extern char dxva2_export_anchor_26 __asm__("_RestoreMonitorFactoryDefaults@4");
extern char dxva2_export_anchor_27 __asm__("_SaveCurrentMonitorSettings@4");
extern char dxva2_export_anchor_28 __asm__("_SaveCurrentSettings@4");
extern char dxva2_export_anchor_29 __asm__("_SetMonitorBrightness@8");
extern char dxva2_export_anchor_30 __asm__("_SetMonitorColorTemperature@8");
extern char dxva2_export_anchor_31 __asm__("_SetMonitorContrast@8");
extern char dxva2_export_anchor_32 __asm__("_SetMonitorDisplayAreaPosition@12");
extern char dxva2_export_anchor_33 __asm__("_SetMonitorDisplayAreaSize@12");
extern char dxva2_export_anchor_34 __asm__("_SetMonitorRedGreenOrBlueDrive@12");
extern char dxva2_export_anchor_35 __asm__("_SetMonitorRedGreenOrBlueGain@12");
extern char dxva2_export_anchor_36 __asm__("_SetVCPFeature@12");
__attribute__((used)) static const void *const dxva2_export_anchors[] = {
    &dxva2_export_anchor_0,
    &dxva2_export_anchor_1,
    &dxva2_export_anchor_2,
    &dxva2_export_anchor_3,
    &dxva2_export_anchor_4,
    &dxva2_export_anchor_5,
    &dxva2_export_anchor_6,
    &dxva2_export_anchor_7,
    &dxva2_export_anchor_8,
    &dxva2_export_anchor_9,
    &dxva2_export_anchor_10,
    &dxva2_export_anchor_11,
    &dxva2_export_anchor_12,
    &dxva2_export_anchor_13,
    &dxva2_export_anchor_14,
    &dxva2_export_anchor_15,
    &dxva2_export_anchor_16,
    &dxva2_export_anchor_17,
    &dxva2_export_anchor_18,
    &dxva2_export_anchor_19,
    &dxva2_export_anchor_20,
    &dxva2_export_anchor_21,
    &dxva2_export_anchor_22,
    &dxva2_export_anchor_23,
    &dxva2_export_anchor_24,
    &dxva2_export_anchor_25,
    &dxva2_export_anchor_26,
    &dxva2_export_anchor_27,
    &dxva2_export_anchor_28,
    &dxva2_export_anchor_29,
    &dxva2_export_anchor_30,
    &dxva2_export_anchor_31,
    &dxva2_export_anchor_32,
    &dxva2_export_anchor_33,
    &dxva2_export_anchor_34,
    &dxva2_export_anchor_35,
    &dxva2_export_anchor_36,
    0,
};
#elif defined(__x86_64__)
extern char dxva2_export_anchor_0 __asm__("CapabilitiesRequestAndCapabilitiesReply");
extern char dxva2_export_anchor_1 __asm__("DXVA2CreateDirect3DDeviceManager9");
extern char dxva2_export_anchor_2 __asm__("DXVA2CreateVideoService");
extern char dxva2_export_anchor_3 __asm__("DXVAHD_CreateDevice");
extern char dxva2_export_anchor_4 __asm__("DegaussMonitor");
extern char dxva2_export_anchor_5 __asm__("DestroyPhysicalMonitor");
extern char dxva2_export_anchor_6 __asm__("DestroyPhysicalMonitors");
extern char dxva2_export_anchor_7 __asm__("GetCapabilitiesStringLength");
extern char dxva2_export_anchor_8 __asm__("GetMonitorBrightness");
extern char dxva2_export_anchor_9 __asm__("GetMonitorCapabilities");
extern char dxva2_export_anchor_10 __asm__("GetMonitorColorTemperature");
extern char dxva2_export_anchor_11 __asm__("GetMonitorContrast");
extern char dxva2_export_anchor_12 __asm__("GetMonitorDisplayAreaPosition");
extern char dxva2_export_anchor_13 __asm__("GetMonitorDisplayAreaSize");
extern char dxva2_export_anchor_14 __asm__("GetMonitorRedGreenOrBlueDrive");
extern char dxva2_export_anchor_15 __asm__("GetMonitorRedGreenOrBlueGain");
extern char dxva2_export_anchor_16 __asm__("GetMonitorTechnologyType");
extern char dxva2_export_anchor_17 __asm__("GetNumberOfPhysicalMonitorsFromHMONITOR");
extern char dxva2_export_anchor_18 __asm__("GetNumberOfPhysicalMonitorsFromIDirect3DDevice9");
extern char dxva2_export_anchor_19 __asm__("GetPhysicalMonitorsFromHMONITOR");
extern char dxva2_export_anchor_20 __asm__("GetPhysicalMonitorsFromIDirect3DDevice9");
extern char dxva2_export_anchor_21 __asm__("GetTimingReport");
extern char dxva2_export_anchor_22 __asm__("GetVCPFeatureAndVCPFeatureReply");
extern char dxva2_export_anchor_23 __asm__("OPMGetVideoOutputsFromHMONITOR");
extern char dxva2_export_anchor_24 __asm__("OPMGetVideoOutputsFromIDirect3DDevice9Object");
extern char dxva2_export_anchor_25 __asm__("RestoreMonitorFactoryColorDefaults");
extern char dxva2_export_anchor_26 __asm__("RestoreMonitorFactoryDefaults");
extern char dxva2_export_anchor_27 __asm__("SaveCurrentMonitorSettings");
extern char dxva2_export_anchor_28 __asm__("SaveCurrentSettings");
extern char dxva2_export_anchor_29 __asm__("SetMonitorBrightness");
extern char dxva2_export_anchor_30 __asm__("SetMonitorColorTemperature");
extern char dxva2_export_anchor_31 __asm__("SetMonitorContrast");
extern char dxva2_export_anchor_32 __asm__("SetMonitorDisplayAreaPosition");
extern char dxva2_export_anchor_33 __asm__("SetMonitorDisplayAreaSize");
extern char dxva2_export_anchor_34 __asm__("SetMonitorRedGreenOrBlueDrive");
extern char dxva2_export_anchor_35 __asm__("SetMonitorRedGreenOrBlueGain");
extern char dxva2_export_anchor_36 __asm__("SetVCPFeature");
__attribute__((used)) static const void *const dxva2_export_anchors[] = {
    &dxva2_export_anchor_0,
    &dxva2_export_anchor_1,
    &dxva2_export_anchor_2,
    &dxva2_export_anchor_3,
    &dxva2_export_anchor_4,
    &dxva2_export_anchor_5,
    &dxva2_export_anchor_6,
    &dxva2_export_anchor_7,
    &dxva2_export_anchor_8,
    &dxva2_export_anchor_9,
    &dxva2_export_anchor_10,
    &dxva2_export_anchor_11,
    &dxva2_export_anchor_12,
    &dxva2_export_anchor_13,
    &dxva2_export_anchor_14,
    &dxva2_export_anchor_15,
    &dxva2_export_anchor_16,
    &dxva2_export_anchor_17,
    &dxva2_export_anchor_18,
    &dxva2_export_anchor_19,
    &dxva2_export_anchor_20,
    &dxva2_export_anchor_21,
    &dxva2_export_anchor_22,
    &dxva2_export_anchor_23,
    &dxva2_export_anchor_24,
    &dxva2_export_anchor_25,
    &dxva2_export_anchor_26,
    &dxva2_export_anchor_27,
    &dxva2_export_anchor_28,
    &dxva2_export_anchor_29,
    &dxva2_export_anchor_30,
    &dxva2_export_anchor_31,
    &dxva2_export_anchor_32,
    &dxva2_export_anchor_33,
    &dxva2_export_anchor_34,
    &dxva2_export_anchor_35,
    &dxva2_export_anchor_36,
    0,
};
#elif defined(__aarch64__)
extern char dxva2_export_anchor_0 __asm__("CapabilitiesRequestAndCapabilitiesReply");
extern char dxva2_export_anchor_1 __asm__("DXVA2CreateDirect3DDeviceManager9");
extern char dxva2_export_anchor_2 __asm__("DXVA2CreateVideoService");
extern char dxva2_export_anchor_3 __asm__("DXVAHD_CreateDevice");
extern char dxva2_export_anchor_4 __asm__("DegaussMonitor");
extern char dxva2_export_anchor_5 __asm__("DestroyPhysicalMonitor");
extern char dxva2_export_anchor_6 __asm__("DestroyPhysicalMonitors");
extern char dxva2_export_anchor_7 __asm__("GetCapabilitiesStringLength");
extern char dxva2_export_anchor_8 __asm__("GetMonitorBrightness");
extern char dxva2_export_anchor_9 __asm__("GetMonitorCapabilities");
extern char dxva2_export_anchor_10 __asm__("GetMonitorColorTemperature");
extern char dxva2_export_anchor_11 __asm__("GetMonitorContrast");
extern char dxva2_export_anchor_12 __asm__("GetMonitorDisplayAreaPosition");
extern char dxva2_export_anchor_13 __asm__("GetMonitorDisplayAreaSize");
extern char dxva2_export_anchor_14 __asm__("GetMonitorRedGreenOrBlueDrive");
extern char dxva2_export_anchor_15 __asm__("GetMonitorRedGreenOrBlueGain");
extern char dxva2_export_anchor_16 __asm__("GetMonitorTechnologyType");
extern char dxva2_export_anchor_17 __asm__("GetNumberOfPhysicalMonitorsFromHMONITOR");
extern char dxva2_export_anchor_18 __asm__("GetNumberOfPhysicalMonitorsFromIDirect3DDevice9");
extern char dxva2_export_anchor_19 __asm__("GetPhysicalMonitorsFromHMONITOR");
extern char dxva2_export_anchor_20 __asm__("GetPhysicalMonitorsFromIDirect3DDevice9");
extern char dxva2_export_anchor_21 __asm__("GetTimingReport");
extern char dxva2_export_anchor_22 __asm__("GetVCPFeatureAndVCPFeatureReply");
extern char dxva2_export_anchor_23 __asm__("OPMGetVideoOutputsFromHMONITOR");
extern char dxva2_export_anchor_24 __asm__("OPMGetVideoOutputsFromIDirect3DDevice9Object");
extern char dxva2_export_anchor_25 __asm__("RestoreMonitorFactoryColorDefaults");
extern char dxva2_export_anchor_26 __asm__("RestoreMonitorFactoryDefaults");
extern char dxva2_export_anchor_27 __asm__("SaveCurrentMonitorSettings");
extern char dxva2_export_anchor_28 __asm__("SaveCurrentSettings");
extern char dxva2_export_anchor_29 __asm__("SetMonitorBrightness");
extern char dxva2_export_anchor_30 __asm__("SetMonitorColorTemperature");
extern char dxva2_export_anchor_31 __asm__("SetMonitorContrast");
extern char dxva2_export_anchor_32 __asm__("SetMonitorDisplayAreaPosition");
extern char dxva2_export_anchor_33 __asm__("SetMonitorDisplayAreaSize");
extern char dxva2_export_anchor_34 __asm__("SetMonitorRedGreenOrBlueDrive");
extern char dxva2_export_anchor_35 __asm__("SetMonitorRedGreenOrBlueGain");
extern char dxva2_export_anchor_36 __asm__("SetVCPFeature");
__attribute__((used)) static const void *const dxva2_export_anchors[] = {
    &dxva2_export_anchor_0,
    &dxva2_export_anchor_1,
    &dxva2_export_anchor_2,
    &dxva2_export_anchor_3,
    &dxva2_export_anchor_4,
    &dxva2_export_anchor_5,
    &dxva2_export_anchor_6,
    &dxva2_export_anchor_7,
    &dxva2_export_anchor_8,
    &dxva2_export_anchor_9,
    &dxva2_export_anchor_10,
    &dxva2_export_anchor_11,
    &dxva2_export_anchor_12,
    &dxva2_export_anchor_13,
    &dxva2_export_anchor_14,
    &dxva2_export_anchor_15,
    &dxva2_export_anchor_16,
    &dxva2_export_anchor_17,
    &dxva2_export_anchor_18,
    &dxva2_export_anchor_19,
    &dxva2_export_anchor_20,
    &dxva2_export_anchor_21,
    &dxva2_export_anchor_22,
    &dxva2_export_anchor_23,
    &dxva2_export_anchor_24,
    &dxva2_export_anchor_25,
    &dxva2_export_anchor_26,
    &dxva2_export_anchor_27,
    &dxva2_export_anchor_28,
    &dxva2_export_anchor_29,
    &dxva2_export_anchor_30,
    &dxva2_export_anchor_31,
    &dxva2_export_anchor_32,
    &dxva2_export_anchor_33,
    &dxva2_export_anchor_34,
    &dxva2_export_anchor_35,
    &dxva2_export_anchor_36,
    0,
};
#endif
