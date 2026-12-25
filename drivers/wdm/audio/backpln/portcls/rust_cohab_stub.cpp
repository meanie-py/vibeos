/* portcls is Rust (sdk/lib/rust/portcls-rust); a CMake target needs one TU. */
typedef int portcls_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char portcls_export_anchor_0 __asm__("_DllInitialize@4");
extern char portcls_export_anchor_1 __asm__("_DllUnload@0");
extern char portcls_export_anchor_2 __asm__("_PcAddAdapterDevice@20");
extern char portcls_export_anchor_3 __asm__("_PcAddContentHandlers@12");
extern char portcls_export_anchor_4 __asm__("_PcCompleteIrp@12");
extern char portcls_export_anchor_5 __asm__("_PcCompletePendingPropertyRequest@8");
extern char portcls_export_anchor_6 __asm__("_PcCreateContentMixed@12");
extern char portcls_export_anchor_7 __asm__("_PcDestroyContent@4");
extern char portcls_export_anchor_8 __asm__("_PcDispatchIrp@8");
extern char portcls_export_anchor_9 __asm__("_PcForwardContentToDeviceObject@12");
extern char portcls_export_anchor_10 __asm__("_PcForwardContentToFileObject@8");
extern char portcls_export_anchor_11 __asm__("_PcForwardContentToInterface@12");
extern char portcls_export_anchor_12 __asm__("_PcForwardIrpSynchronous@8");
extern char portcls_export_anchor_13 __asm__("_PcGetContentRights@8");
extern char portcls_export_anchor_14 __asm__("_PcGetDeviceProperty@20");
extern char portcls_export_anchor_15 __asm__("_PcGetTimeInterval@8");
extern char portcls_export_anchor_16 __asm__("_PcInitializeAdapterDriver@12");
extern char portcls_export_anchor_17 __asm__("_PcNewDmaChannel@20");
extern char portcls_export_anchor_18 __asm__("_PcNewInterruptSync@20");
extern char portcls_export_anchor_19 __asm__("_PcNewMiniport@8");
extern char portcls_export_anchor_20 __asm__("_PcNewPort@8");
extern char portcls_export_anchor_21 __asm__("_PcNewRegistryKey@36");
extern char portcls_export_anchor_22 __asm__("_PcNewResourceList@20");
extern char portcls_export_anchor_23 __asm__("_PcNewResourceSublist@20");
extern char portcls_export_anchor_24 __asm__("_PcNewServiceGroup@8");
extern char portcls_export_anchor_25 __asm__("_PcRegisterAdapterPowerManagement@8");
extern char portcls_export_anchor_26 __asm__("_PcRegisterIoTimeout@12");
extern char portcls_export_anchor_27 __asm__("_PcRegisterPhysicalConnection@20");
extern char portcls_export_anchor_28 __asm__("_PcRegisterPhysicalConnectionFromExternal@20");
extern char portcls_export_anchor_29 __asm__("_PcRegisterPhysicalConnectionToExternal@20");
extern char portcls_export_anchor_30 __asm__("_PcRegisterSubdevice@12");
extern char portcls_export_anchor_31 __asm__("_PcRequestNewPowerState@8");
extern char portcls_export_anchor_32 __asm__("_PcUnregisterAdapterPowerManagement@4");
extern char portcls_export_anchor_33 __asm__("_PcUnregisterIoTimeout@12");
__attribute__((used)) static const void *const portcls_export_anchors[] = {
    &portcls_export_anchor_0,
    &portcls_export_anchor_1,
    &portcls_export_anchor_2,
    &portcls_export_anchor_3,
    &portcls_export_anchor_4,
    &portcls_export_anchor_5,
    &portcls_export_anchor_6,
    &portcls_export_anchor_7,
    &portcls_export_anchor_8,
    &portcls_export_anchor_9,
    &portcls_export_anchor_10,
    &portcls_export_anchor_11,
    &portcls_export_anchor_12,
    &portcls_export_anchor_13,
    &portcls_export_anchor_14,
    &portcls_export_anchor_15,
    &portcls_export_anchor_16,
    &portcls_export_anchor_17,
    &portcls_export_anchor_18,
    &portcls_export_anchor_19,
    &portcls_export_anchor_20,
    &portcls_export_anchor_21,
    &portcls_export_anchor_22,
    &portcls_export_anchor_23,
    &portcls_export_anchor_24,
    &portcls_export_anchor_25,
    &portcls_export_anchor_26,
    &portcls_export_anchor_27,
    &portcls_export_anchor_28,
    &portcls_export_anchor_29,
    &portcls_export_anchor_30,
    &portcls_export_anchor_31,
    &portcls_export_anchor_32,
    &portcls_export_anchor_33,
    0,
};
#elif defined(__x86_64__)
extern char portcls_export_anchor_0 __asm__("DllInitialize");
extern char portcls_export_anchor_1 __asm__("DllUnload");
extern char portcls_export_anchor_2 __asm__("PcAddAdapterDevice");
extern char portcls_export_anchor_3 __asm__("PcAddContentHandlers");
extern char portcls_export_anchor_4 __asm__("PcCompleteIrp");
extern char portcls_export_anchor_5 __asm__("PcCompletePendingPropertyRequest");
extern char portcls_export_anchor_6 __asm__("PcCreateContentMixed");
extern char portcls_export_anchor_7 __asm__("PcDestroyContent");
extern char portcls_export_anchor_8 __asm__("PcDispatchIrp");
extern char portcls_export_anchor_9 __asm__("PcForwardContentToDeviceObject");
extern char portcls_export_anchor_10 __asm__("PcForwardContentToFileObject");
extern char portcls_export_anchor_11 __asm__("PcForwardContentToInterface");
extern char portcls_export_anchor_12 __asm__("PcForwardIrpSynchronous");
extern char portcls_export_anchor_13 __asm__("PcGetContentRights");
extern char portcls_export_anchor_14 __asm__("PcGetDeviceProperty");
extern char portcls_export_anchor_15 __asm__("PcGetTimeInterval");
extern char portcls_export_anchor_16 __asm__("PcInitializeAdapterDriver");
extern char portcls_export_anchor_17 __asm__("PcNewDmaChannel");
extern char portcls_export_anchor_18 __asm__("PcNewInterruptSync");
extern char portcls_export_anchor_19 __asm__("PcNewMiniport");
extern char portcls_export_anchor_20 __asm__("PcNewPort");
extern char portcls_export_anchor_21 __asm__("PcNewRegistryKey");
extern char portcls_export_anchor_22 __asm__("PcNewResourceList");
extern char portcls_export_anchor_23 __asm__("PcNewResourceSublist");
extern char portcls_export_anchor_24 __asm__("PcNewServiceGroup");
extern char portcls_export_anchor_25 __asm__("PcRegisterAdapterPowerManagement");
extern char portcls_export_anchor_26 __asm__("PcRegisterIoTimeout");
extern char portcls_export_anchor_27 __asm__("PcRegisterPhysicalConnection");
extern char portcls_export_anchor_28 __asm__("PcRegisterPhysicalConnectionFromExternal");
extern char portcls_export_anchor_29 __asm__("PcRegisterPhysicalConnectionToExternal");
extern char portcls_export_anchor_30 __asm__("PcRegisterSubdevice");
extern char portcls_export_anchor_31 __asm__("PcRequestNewPowerState");
extern char portcls_export_anchor_32 __asm__("PcUnregisterAdapterPowerManagement");
extern char portcls_export_anchor_33 __asm__("PcUnregisterIoTimeout");
__attribute__((used)) static const void *const portcls_export_anchors[] = {
    &portcls_export_anchor_0,
    &portcls_export_anchor_1,
    &portcls_export_anchor_2,
    &portcls_export_anchor_3,
    &portcls_export_anchor_4,
    &portcls_export_anchor_5,
    &portcls_export_anchor_6,
    &portcls_export_anchor_7,
    &portcls_export_anchor_8,
    &portcls_export_anchor_9,
    &portcls_export_anchor_10,
    &portcls_export_anchor_11,
    &portcls_export_anchor_12,
    &portcls_export_anchor_13,
    &portcls_export_anchor_14,
    &portcls_export_anchor_15,
    &portcls_export_anchor_16,
    &portcls_export_anchor_17,
    &portcls_export_anchor_18,
    &portcls_export_anchor_19,
    &portcls_export_anchor_20,
    &portcls_export_anchor_21,
    &portcls_export_anchor_22,
    &portcls_export_anchor_23,
    &portcls_export_anchor_24,
    &portcls_export_anchor_25,
    &portcls_export_anchor_26,
    &portcls_export_anchor_27,
    &portcls_export_anchor_28,
    &portcls_export_anchor_29,
    &portcls_export_anchor_30,
    &portcls_export_anchor_31,
    &portcls_export_anchor_32,
    &portcls_export_anchor_33,
    0,
};
#elif defined(__aarch64__)
extern char portcls_export_anchor_0 __asm__("DllInitialize");
extern char portcls_export_anchor_1 __asm__("DllUnload");
extern char portcls_export_anchor_2 __asm__("PcAddAdapterDevice");
extern char portcls_export_anchor_3 __asm__("PcAddContentHandlers");
extern char portcls_export_anchor_4 __asm__("PcCompleteIrp");
extern char portcls_export_anchor_5 __asm__("PcCompletePendingPropertyRequest");
extern char portcls_export_anchor_6 __asm__("PcCreateContentMixed");
extern char portcls_export_anchor_7 __asm__("PcDestroyContent");
extern char portcls_export_anchor_8 __asm__("PcDispatchIrp");
extern char portcls_export_anchor_9 __asm__("PcForwardContentToDeviceObject");
extern char portcls_export_anchor_10 __asm__("PcForwardContentToFileObject");
extern char portcls_export_anchor_11 __asm__("PcForwardContentToInterface");
extern char portcls_export_anchor_12 __asm__("PcForwardIrpSynchronous");
extern char portcls_export_anchor_13 __asm__("PcGetContentRights");
extern char portcls_export_anchor_14 __asm__("PcGetDeviceProperty");
extern char portcls_export_anchor_15 __asm__("PcGetTimeInterval");
extern char portcls_export_anchor_16 __asm__("PcInitializeAdapterDriver");
extern char portcls_export_anchor_17 __asm__("PcNewDmaChannel");
extern char portcls_export_anchor_18 __asm__("PcNewInterruptSync");
extern char portcls_export_anchor_19 __asm__("PcNewMiniport");
extern char portcls_export_anchor_20 __asm__("PcNewPort");
extern char portcls_export_anchor_21 __asm__("PcNewRegistryKey");
extern char portcls_export_anchor_22 __asm__("PcNewResourceList");
extern char portcls_export_anchor_23 __asm__("PcNewResourceSublist");
extern char portcls_export_anchor_24 __asm__("PcNewServiceGroup");
extern char portcls_export_anchor_25 __asm__("PcRegisterAdapterPowerManagement");
extern char portcls_export_anchor_26 __asm__("PcRegisterIoTimeout");
extern char portcls_export_anchor_27 __asm__("PcRegisterPhysicalConnection");
extern char portcls_export_anchor_28 __asm__("PcRegisterPhysicalConnectionFromExternal");
extern char portcls_export_anchor_29 __asm__("PcRegisterPhysicalConnectionToExternal");
extern char portcls_export_anchor_30 __asm__("PcRegisterSubdevice");
extern char portcls_export_anchor_31 __asm__("PcRequestNewPowerState");
extern char portcls_export_anchor_32 __asm__("PcUnregisterAdapterPowerManagement");
extern char portcls_export_anchor_33 __asm__("PcUnregisterIoTimeout");
__attribute__((used)) static const void *const portcls_export_anchors[] = {
    &portcls_export_anchor_0,
    &portcls_export_anchor_1,
    &portcls_export_anchor_2,
    &portcls_export_anchor_3,
    &portcls_export_anchor_4,
    &portcls_export_anchor_5,
    &portcls_export_anchor_6,
    &portcls_export_anchor_7,
    &portcls_export_anchor_8,
    &portcls_export_anchor_9,
    &portcls_export_anchor_10,
    &portcls_export_anchor_11,
    &portcls_export_anchor_12,
    &portcls_export_anchor_13,
    &portcls_export_anchor_14,
    &portcls_export_anchor_15,
    &portcls_export_anchor_16,
    &portcls_export_anchor_17,
    &portcls_export_anchor_18,
    &portcls_export_anchor_19,
    &portcls_export_anchor_20,
    &portcls_export_anchor_21,
    &portcls_export_anchor_22,
    &portcls_export_anchor_23,
    &portcls_export_anchor_24,
    &portcls_export_anchor_25,
    &portcls_export_anchor_26,
    &portcls_export_anchor_27,
    &portcls_export_anchor_28,
    &portcls_export_anchor_29,
    &portcls_export_anchor_30,
    &portcls_export_anchor_31,
    &portcls_export_anchor_32,
    &portcls_export_anchor_33,
    0,
};
#endif
