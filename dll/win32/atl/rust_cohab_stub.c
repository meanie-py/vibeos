/* atl is Rust (sdk/lib/rust/atl-rust); a CMake target needs one TU. */
typedef int atl_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char atl_export_anchor_0 __asm__("_AtlAdvise@16");
extern char atl_export_anchor_1 __asm__("_AtlAxAttachControl@12");
extern char atl_export_anchor_2 __asm__("_AtlAxCreateControl@16");
extern char atl_export_anchor_3 __asm__("_AtlAxCreateControlEx@28");
extern char atl_export_anchor_4 __asm__("_AtlAxCreateDialogA@20");
extern char atl_export_anchor_5 __asm__("_AtlAxCreateDialogW@20");
extern char atl_export_anchor_6 __asm__("_AtlAxDialogBoxA@20");
extern char atl_export_anchor_7 __asm__("_AtlAxDialogBoxW@20");
extern char atl_export_anchor_8 __asm__("_AtlAxGetControl@8");
extern char atl_export_anchor_9 __asm__("_AtlAxGetHost@8");
extern char atl_export_anchor_10 __asm__("_AtlAxWinInit@0");
extern char atl_export_anchor_11 __asm__("_AtlComPtrAssign@8");
extern char atl_export_anchor_12 __asm__("_AtlComQIPtrAssign@12");
extern char atl_export_anchor_13 __asm__("_AtlCreateTargetDC@8");
extern char atl_export_anchor_14 __asm__("_AtlFreeMarshalStream@4");
extern char atl_export_anchor_15 __asm__("_AtlGetObjectSourceInterface@20");
extern char atl_export_anchor_16 __asm__("_AtlGetVersion@4");
extern char atl_export_anchor_17 __asm__("_AtlHiMetricToPixel@8");
extern char atl_export_anchor_18 __asm__("_AtlIPersistPropertyBag_Load@20");
extern char atl_export_anchor_19 __asm__("_AtlIPersistPropertyBag_Save@24");
extern char atl_export_anchor_20 __asm__("_AtlIPersistStreamInit_Load@16");
extern char atl_export_anchor_21 __asm__("_AtlIPersistStreamInit_Save@20");
extern char atl_export_anchor_22 __asm__("_AtlInternalQueryInterface@16");
extern char atl_export_anchor_23 __asm__("_AtlMarshalPtrInProc@12");
extern char atl_export_anchor_24 __asm__("_AtlModuleAddCreateWndData@12");
extern char atl_export_anchor_25 __asm__("_AtlModuleAddTermFunc@12");
extern char atl_export_anchor_26 __asm__("_AtlModuleExtractCreateWndData@4");
extern char atl_export_anchor_27 __asm__("_AtlModuleGetClassObject@16");
extern char atl_export_anchor_28 __asm__("_AtlModuleInit@12");
extern char atl_export_anchor_29 __asm__("_AtlModuleLoadTypeLib@16");
extern char atl_export_anchor_30 __asm__("_AtlModuleRegisterClassObjects@12");
extern char atl_export_anchor_31 __asm__("_AtlModuleRegisterServer@12");
extern char atl_export_anchor_32 __asm__("_AtlModuleRegisterTypeLib@8");
extern char atl_export_anchor_33 __asm__("_AtlModuleRegisterWndClassInfoA@12");
extern char atl_export_anchor_34 __asm__("_AtlModuleRegisterWndClassInfoW@12");
extern char atl_export_anchor_35 __asm__("_AtlModuleRevokeClassObjects@4");
extern char atl_export_anchor_36 __asm__("_AtlModuleTerm@4");
extern char atl_export_anchor_37 __asm__("_AtlModuleUnregisterServer@8");
extern char atl_export_anchor_38 __asm__("_AtlModuleUnregisterServerEx@12");
extern char atl_export_anchor_39 __asm__("_AtlModuleUpdateRegistryFromResourceD@20");
extern char atl_export_anchor_40 __asm__("_AtlPixelToHiMetric@8");
extern char atl_export_anchor_41 __asm__("_AtlRegisterClassCategoriesHelper@12");
extern char atl_export_anchor_42 __asm__("_AtlUnadvise@12");
extern char atl_export_anchor_43 __asm__("_AtlUnmarshalPtr@12");
extern char atl_export_anchor_44 __asm__("_AtlWaitWithMessageLoop@4");
extern char atl_export_anchor_45 __asm__("_DllCanUnloadNow@0");
extern char atl_export_anchor_46 __asm__("_DllGetClassObject@12");
extern char atl_export_anchor_47 __asm__("_DllRegisterServer@0");
extern char atl_export_anchor_48 __asm__("_DllUnregisterServer@0");
__attribute__((used)) static const void *const atl_export_anchors[] = {
    &atl_export_anchor_0,
    &atl_export_anchor_1,
    &atl_export_anchor_2,
    &atl_export_anchor_3,
    &atl_export_anchor_4,
    &atl_export_anchor_5,
    &atl_export_anchor_6,
    &atl_export_anchor_7,
    &atl_export_anchor_8,
    &atl_export_anchor_9,
    &atl_export_anchor_10,
    &atl_export_anchor_11,
    &atl_export_anchor_12,
    &atl_export_anchor_13,
    &atl_export_anchor_14,
    &atl_export_anchor_15,
    &atl_export_anchor_16,
    &atl_export_anchor_17,
    &atl_export_anchor_18,
    &atl_export_anchor_19,
    &atl_export_anchor_20,
    &atl_export_anchor_21,
    &atl_export_anchor_22,
    &atl_export_anchor_23,
    &atl_export_anchor_24,
    &atl_export_anchor_25,
    &atl_export_anchor_26,
    &atl_export_anchor_27,
    &atl_export_anchor_28,
    &atl_export_anchor_29,
    &atl_export_anchor_30,
    &atl_export_anchor_31,
    &atl_export_anchor_32,
    &atl_export_anchor_33,
    &atl_export_anchor_34,
    &atl_export_anchor_35,
    &atl_export_anchor_36,
    &atl_export_anchor_37,
    &atl_export_anchor_38,
    &atl_export_anchor_39,
    &atl_export_anchor_40,
    &atl_export_anchor_41,
    &atl_export_anchor_42,
    &atl_export_anchor_43,
    &atl_export_anchor_44,
    &atl_export_anchor_45,
    &atl_export_anchor_46,
    &atl_export_anchor_47,
    &atl_export_anchor_48,
    0,
};
#elif defined(__x86_64__)
extern char atl_export_anchor_0 __asm__("AtlAdvise");
extern char atl_export_anchor_1 __asm__("AtlAxAttachControl");
extern char atl_export_anchor_2 __asm__("AtlAxCreateControl");
extern char atl_export_anchor_3 __asm__("AtlAxCreateControlEx");
extern char atl_export_anchor_4 __asm__("AtlAxCreateDialogA");
extern char atl_export_anchor_5 __asm__("AtlAxCreateDialogW");
extern char atl_export_anchor_6 __asm__("AtlAxDialogBoxA");
extern char atl_export_anchor_7 __asm__("AtlAxDialogBoxW");
extern char atl_export_anchor_8 __asm__("AtlAxGetControl");
extern char atl_export_anchor_9 __asm__("AtlAxGetHost");
extern char atl_export_anchor_10 __asm__("AtlAxWinInit");
extern char atl_export_anchor_11 __asm__("AtlComPtrAssign");
extern char atl_export_anchor_12 __asm__("AtlComQIPtrAssign");
extern char atl_export_anchor_13 __asm__("AtlCreateTargetDC");
extern char atl_export_anchor_14 __asm__("AtlFreeMarshalStream");
extern char atl_export_anchor_15 __asm__("AtlGetObjectSourceInterface");
extern char atl_export_anchor_16 __asm__("AtlGetVersion");
extern char atl_export_anchor_17 __asm__("AtlHiMetricToPixel");
extern char atl_export_anchor_18 __asm__("AtlIPersistPropertyBag_Load");
extern char atl_export_anchor_19 __asm__("AtlIPersistPropertyBag_Save");
extern char atl_export_anchor_20 __asm__("AtlIPersistStreamInit_Load");
extern char atl_export_anchor_21 __asm__("AtlIPersistStreamInit_Save");
extern char atl_export_anchor_22 __asm__("AtlInternalQueryInterface");
extern char atl_export_anchor_23 __asm__("AtlMarshalPtrInProc");
extern char atl_export_anchor_24 __asm__("AtlModuleAddCreateWndData");
extern char atl_export_anchor_25 __asm__("AtlModuleAddTermFunc");
extern char atl_export_anchor_26 __asm__("AtlModuleExtractCreateWndData");
extern char atl_export_anchor_27 __asm__("AtlModuleGetClassObject");
extern char atl_export_anchor_28 __asm__("AtlModuleInit");
extern char atl_export_anchor_29 __asm__("AtlModuleLoadTypeLib");
extern char atl_export_anchor_30 __asm__("AtlModuleRegisterClassObjects");
extern char atl_export_anchor_31 __asm__("AtlModuleRegisterServer");
extern char atl_export_anchor_32 __asm__("AtlModuleRegisterTypeLib");
extern char atl_export_anchor_33 __asm__("AtlModuleRegisterWndClassInfoA");
extern char atl_export_anchor_34 __asm__("AtlModuleRegisterWndClassInfoW");
extern char atl_export_anchor_35 __asm__("AtlModuleRevokeClassObjects");
extern char atl_export_anchor_36 __asm__("AtlModuleTerm");
extern char atl_export_anchor_37 __asm__("AtlModuleUnregisterServer");
extern char atl_export_anchor_38 __asm__("AtlModuleUnregisterServerEx");
extern char atl_export_anchor_39 __asm__("AtlModuleUpdateRegistryFromResourceD");
extern char atl_export_anchor_40 __asm__("AtlPixelToHiMetric");
extern char atl_export_anchor_41 __asm__("AtlRegisterClassCategoriesHelper");
extern char atl_export_anchor_42 __asm__("AtlUnadvise");
extern char atl_export_anchor_43 __asm__("AtlUnmarshalPtr");
extern char atl_export_anchor_44 __asm__("AtlWaitWithMessageLoop");
extern char atl_export_anchor_45 __asm__("DllCanUnloadNow");
extern char atl_export_anchor_46 __asm__("DllGetClassObject");
extern char atl_export_anchor_47 __asm__("DllRegisterServer");
extern char atl_export_anchor_48 __asm__("DllUnregisterServer");
__attribute__((used)) static const void *const atl_export_anchors[] = {
    &atl_export_anchor_0,
    &atl_export_anchor_1,
    &atl_export_anchor_2,
    &atl_export_anchor_3,
    &atl_export_anchor_4,
    &atl_export_anchor_5,
    &atl_export_anchor_6,
    &atl_export_anchor_7,
    &atl_export_anchor_8,
    &atl_export_anchor_9,
    &atl_export_anchor_10,
    &atl_export_anchor_11,
    &atl_export_anchor_12,
    &atl_export_anchor_13,
    &atl_export_anchor_14,
    &atl_export_anchor_15,
    &atl_export_anchor_16,
    &atl_export_anchor_17,
    &atl_export_anchor_18,
    &atl_export_anchor_19,
    &atl_export_anchor_20,
    &atl_export_anchor_21,
    &atl_export_anchor_22,
    &atl_export_anchor_23,
    &atl_export_anchor_24,
    &atl_export_anchor_25,
    &atl_export_anchor_26,
    &atl_export_anchor_27,
    &atl_export_anchor_28,
    &atl_export_anchor_29,
    &atl_export_anchor_30,
    &atl_export_anchor_31,
    &atl_export_anchor_32,
    &atl_export_anchor_33,
    &atl_export_anchor_34,
    &atl_export_anchor_35,
    &atl_export_anchor_36,
    &atl_export_anchor_37,
    &atl_export_anchor_38,
    &atl_export_anchor_39,
    &atl_export_anchor_40,
    &atl_export_anchor_41,
    &atl_export_anchor_42,
    &atl_export_anchor_43,
    &atl_export_anchor_44,
    &atl_export_anchor_45,
    &atl_export_anchor_46,
    &atl_export_anchor_47,
    &atl_export_anchor_48,
    0,
};
#elif defined(__aarch64__)
extern char atl_export_anchor_0 __asm__("AtlAdvise");
extern char atl_export_anchor_1 __asm__("AtlAxAttachControl");
extern char atl_export_anchor_2 __asm__("AtlAxCreateControl");
extern char atl_export_anchor_3 __asm__("AtlAxCreateControlEx");
extern char atl_export_anchor_4 __asm__("AtlAxCreateDialogA");
extern char atl_export_anchor_5 __asm__("AtlAxCreateDialogW");
extern char atl_export_anchor_6 __asm__("AtlAxDialogBoxA");
extern char atl_export_anchor_7 __asm__("AtlAxDialogBoxW");
extern char atl_export_anchor_8 __asm__("AtlAxGetControl");
extern char atl_export_anchor_9 __asm__("AtlAxGetHost");
extern char atl_export_anchor_10 __asm__("AtlAxWinInit");
extern char atl_export_anchor_11 __asm__("AtlComPtrAssign");
extern char atl_export_anchor_12 __asm__("AtlComQIPtrAssign");
extern char atl_export_anchor_13 __asm__("AtlCreateTargetDC");
extern char atl_export_anchor_14 __asm__("AtlFreeMarshalStream");
extern char atl_export_anchor_15 __asm__("AtlGetObjectSourceInterface");
extern char atl_export_anchor_16 __asm__("AtlGetVersion");
extern char atl_export_anchor_17 __asm__("AtlHiMetricToPixel");
extern char atl_export_anchor_18 __asm__("AtlIPersistPropertyBag_Load");
extern char atl_export_anchor_19 __asm__("AtlIPersistPropertyBag_Save");
extern char atl_export_anchor_20 __asm__("AtlIPersistStreamInit_Load");
extern char atl_export_anchor_21 __asm__("AtlIPersistStreamInit_Save");
extern char atl_export_anchor_22 __asm__("AtlInternalQueryInterface");
extern char atl_export_anchor_23 __asm__("AtlMarshalPtrInProc");
extern char atl_export_anchor_24 __asm__("AtlModuleAddCreateWndData");
extern char atl_export_anchor_25 __asm__("AtlModuleAddTermFunc");
extern char atl_export_anchor_26 __asm__("AtlModuleExtractCreateWndData");
extern char atl_export_anchor_27 __asm__("AtlModuleGetClassObject");
extern char atl_export_anchor_28 __asm__("AtlModuleInit");
extern char atl_export_anchor_29 __asm__("AtlModuleLoadTypeLib");
extern char atl_export_anchor_30 __asm__("AtlModuleRegisterClassObjects");
extern char atl_export_anchor_31 __asm__("AtlModuleRegisterServer");
extern char atl_export_anchor_32 __asm__("AtlModuleRegisterTypeLib");
extern char atl_export_anchor_33 __asm__("AtlModuleRegisterWndClassInfoA");
extern char atl_export_anchor_34 __asm__("AtlModuleRegisterWndClassInfoW");
extern char atl_export_anchor_35 __asm__("AtlModuleRevokeClassObjects");
extern char atl_export_anchor_36 __asm__("AtlModuleTerm");
extern char atl_export_anchor_37 __asm__("AtlModuleUnregisterServer");
extern char atl_export_anchor_38 __asm__("AtlModuleUnregisterServerEx");
extern char atl_export_anchor_39 __asm__("AtlModuleUpdateRegistryFromResourceD");
extern char atl_export_anchor_40 __asm__("AtlPixelToHiMetric");
extern char atl_export_anchor_41 __asm__("AtlRegisterClassCategoriesHelper");
extern char atl_export_anchor_42 __asm__("AtlUnadvise");
extern char atl_export_anchor_43 __asm__("AtlUnmarshalPtr");
extern char atl_export_anchor_44 __asm__("AtlWaitWithMessageLoop");
extern char atl_export_anchor_45 __asm__("DllCanUnloadNow");
extern char atl_export_anchor_46 __asm__("DllGetClassObject");
extern char atl_export_anchor_47 __asm__("DllRegisterServer");
extern char atl_export_anchor_48 __asm__("DllUnregisterServer");
__attribute__((used)) static const void *const atl_export_anchors[] = {
    &atl_export_anchor_0,
    &atl_export_anchor_1,
    &atl_export_anchor_2,
    &atl_export_anchor_3,
    &atl_export_anchor_4,
    &atl_export_anchor_5,
    &atl_export_anchor_6,
    &atl_export_anchor_7,
    &atl_export_anchor_8,
    &atl_export_anchor_9,
    &atl_export_anchor_10,
    &atl_export_anchor_11,
    &atl_export_anchor_12,
    &atl_export_anchor_13,
    &atl_export_anchor_14,
    &atl_export_anchor_15,
    &atl_export_anchor_16,
    &atl_export_anchor_17,
    &atl_export_anchor_18,
    &atl_export_anchor_19,
    &atl_export_anchor_20,
    &atl_export_anchor_21,
    &atl_export_anchor_22,
    &atl_export_anchor_23,
    &atl_export_anchor_24,
    &atl_export_anchor_25,
    &atl_export_anchor_26,
    &atl_export_anchor_27,
    &atl_export_anchor_28,
    &atl_export_anchor_29,
    &atl_export_anchor_30,
    &atl_export_anchor_31,
    &atl_export_anchor_32,
    &atl_export_anchor_33,
    &atl_export_anchor_34,
    &atl_export_anchor_35,
    &atl_export_anchor_36,
    &atl_export_anchor_37,
    &atl_export_anchor_38,
    &atl_export_anchor_39,
    &atl_export_anchor_40,
    &atl_export_anchor_41,
    &atl_export_anchor_42,
    &atl_export_anchor_43,
    &atl_export_anchor_44,
    &atl_export_anchor_45,
    &atl_export_anchor_46,
    &atl_export_anchor_47,
    &atl_export_anchor_48,
    0,
};
#endif
