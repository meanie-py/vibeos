/* bluetoothapis is Rust (sdk/lib/rust/bluetoothapis-rust); a CMake target needs one TU. */
typedef int bluetoothapis_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char bluetoothapis_export_anchor_0 __asm__("_BluetoothFindDeviceClose@4");
extern char bluetoothapis_export_anchor_1 __asm__("_BluetoothFindFirstDevice@8");
extern char bluetoothapis_export_anchor_2 __asm__("_BluetoothFindFirstRadio@8");
extern char bluetoothapis_export_anchor_3 __asm__("_BluetoothFindNextDevice@8");
extern char bluetoothapis_export_anchor_4 __asm__("_BluetoothFindNextRadio@8");
extern char bluetoothapis_export_anchor_5 __asm__("_BluetoothFindRadioClose@4");
extern char bluetoothapis_export_anchor_6 __asm__("_BluetoothGATTGetCharacteristicValue@24");
extern char bluetoothapis_export_anchor_7 __asm__("_BluetoothGATTGetCharacteristics@24");
extern char bluetoothapis_export_anchor_8 __asm__("_BluetoothGATTGetDescriptors@24");
extern char bluetoothapis_export_anchor_9 __asm__("_BluetoothGATTGetServices@20");
extern char bluetoothapis_export_anchor_10 __asm__("_BluetoothGATTRegisterEvent@28");
extern char bluetoothapis_export_anchor_11 __asm__("_BluetoothGATTSetCharacteristicValue@24");
extern char bluetoothapis_export_anchor_12 __asm__("_BluetoothGATTSetDescriptorValue@16");
extern char bluetoothapis_export_anchor_13 __asm__("_BluetoothGATTUnregisterEvent@8");
extern char bluetoothapis_export_anchor_14 __asm__("_BluetoothGetRadioInfo@8");
extern char bluetoothapis_export_anchor_15 __asm__("_BluetoothRegisterForAuthenticationEx@16");
extern char bluetoothapis_export_anchor_16 __asm__("_BluetoothSdpEnumAttributes@16");
extern char bluetoothapis_export_anchor_17 __asm__("_BluetoothSdpGetAttributeValue@16");
extern char bluetoothapis_export_anchor_18 __asm__("_BluetoothSdpGetContainerElementData@16");
extern char bluetoothapis_export_anchor_19 __asm__("_BluetoothSdpGetElementData@12");
extern char bluetoothapis_export_anchor_20 __asm__("_BluetoothUnregisterAuthentication@4");
extern char bluetoothapis_export_anchor_21 __asm__("_DllCanUnloadNow@0");
__attribute__((used)) static const void *const bluetoothapis_export_anchors[] = {
    &bluetoothapis_export_anchor_0,
    &bluetoothapis_export_anchor_1,
    &bluetoothapis_export_anchor_2,
    &bluetoothapis_export_anchor_3,
    &bluetoothapis_export_anchor_4,
    &bluetoothapis_export_anchor_5,
    &bluetoothapis_export_anchor_6,
    &bluetoothapis_export_anchor_7,
    &bluetoothapis_export_anchor_8,
    &bluetoothapis_export_anchor_9,
    &bluetoothapis_export_anchor_10,
    &bluetoothapis_export_anchor_11,
    &bluetoothapis_export_anchor_12,
    &bluetoothapis_export_anchor_13,
    &bluetoothapis_export_anchor_14,
    &bluetoothapis_export_anchor_15,
    &bluetoothapis_export_anchor_16,
    &bluetoothapis_export_anchor_17,
    &bluetoothapis_export_anchor_18,
    &bluetoothapis_export_anchor_19,
    &bluetoothapis_export_anchor_20,
    &bluetoothapis_export_anchor_21,
    0,
};
#elif defined(__x86_64__)
extern char bluetoothapis_export_anchor_0 __asm__("BluetoothFindDeviceClose");
extern char bluetoothapis_export_anchor_1 __asm__("BluetoothFindFirstDevice");
extern char bluetoothapis_export_anchor_2 __asm__("BluetoothFindFirstRadio");
extern char bluetoothapis_export_anchor_3 __asm__("BluetoothFindNextDevice");
extern char bluetoothapis_export_anchor_4 __asm__("BluetoothFindNextRadio");
extern char bluetoothapis_export_anchor_5 __asm__("BluetoothFindRadioClose");
extern char bluetoothapis_export_anchor_6 __asm__("BluetoothGATTGetCharacteristicValue");
extern char bluetoothapis_export_anchor_7 __asm__("BluetoothGATTGetCharacteristics");
extern char bluetoothapis_export_anchor_8 __asm__("BluetoothGATTGetDescriptors");
extern char bluetoothapis_export_anchor_9 __asm__("BluetoothGATTGetServices");
extern char bluetoothapis_export_anchor_10 __asm__("BluetoothGATTRegisterEvent");
extern char bluetoothapis_export_anchor_11 __asm__("BluetoothGATTSetCharacteristicValue");
extern char bluetoothapis_export_anchor_12 __asm__("BluetoothGATTSetDescriptorValue");
extern char bluetoothapis_export_anchor_13 __asm__("BluetoothGATTUnregisterEvent");
extern char bluetoothapis_export_anchor_14 __asm__("BluetoothGetRadioInfo");
extern char bluetoothapis_export_anchor_15 __asm__("BluetoothRegisterForAuthenticationEx");
extern char bluetoothapis_export_anchor_16 __asm__("BluetoothSdpEnumAttributes");
extern char bluetoothapis_export_anchor_17 __asm__("BluetoothSdpGetAttributeValue");
extern char bluetoothapis_export_anchor_18 __asm__("BluetoothSdpGetContainerElementData");
extern char bluetoothapis_export_anchor_19 __asm__("BluetoothSdpGetElementData");
extern char bluetoothapis_export_anchor_20 __asm__("BluetoothUnregisterAuthentication");
extern char bluetoothapis_export_anchor_21 __asm__("DllCanUnloadNow");
__attribute__((used)) static const void *const bluetoothapis_export_anchors[] = {
    &bluetoothapis_export_anchor_0,
    &bluetoothapis_export_anchor_1,
    &bluetoothapis_export_anchor_2,
    &bluetoothapis_export_anchor_3,
    &bluetoothapis_export_anchor_4,
    &bluetoothapis_export_anchor_5,
    &bluetoothapis_export_anchor_6,
    &bluetoothapis_export_anchor_7,
    &bluetoothapis_export_anchor_8,
    &bluetoothapis_export_anchor_9,
    &bluetoothapis_export_anchor_10,
    &bluetoothapis_export_anchor_11,
    &bluetoothapis_export_anchor_12,
    &bluetoothapis_export_anchor_13,
    &bluetoothapis_export_anchor_14,
    &bluetoothapis_export_anchor_15,
    &bluetoothapis_export_anchor_16,
    &bluetoothapis_export_anchor_17,
    &bluetoothapis_export_anchor_18,
    &bluetoothapis_export_anchor_19,
    &bluetoothapis_export_anchor_20,
    &bluetoothapis_export_anchor_21,
    0,
};
#elif defined(__aarch64__)
extern char bluetoothapis_export_anchor_0 __asm__("BluetoothFindDeviceClose");
extern char bluetoothapis_export_anchor_1 __asm__("BluetoothFindFirstDevice");
extern char bluetoothapis_export_anchor_2 __asm__("BluetoothFindFirstRadio");
extern char bluetoothapis_export_anchor_3 __asm__("BluetoothFindNextDevice");
extern char bluetoothapis_export_anchor_4 __asm__("BluetoothFindNextRadio");
extern char bluetoothapis_export_anchor_5 __asm__("BluetoothFindRadioClose");
extern char bluetoothapis_export_anchor_6 __asm__("BluetoothGATTGetCharacteristicValue");
extern char bluetoothapis_export_anchor_7 __asm__("BluetoothGATTGetCharacteristics");
extern char bluetoothapis_export_anchor_8 __asm__("BluetoothGATTGetDescriptors");
extern char bluetoothapis_export_anchor_9 __asm__("BluetoothGATTGetServices");
extern char bluetoothapis_export_anchor_10 __asm__("BluetoothGATTRegisterEvent");
extern char bluetoothapis_export_anchor_11 __asm__("BluetoothGATTSetCharacteristicValue");
extern char bluetoothapis_export_anchor_12 __asm__("BluetoothGATTSetDescriptorValue");
extern char bluetoothapis_export_anchor_13 __asm__("BluetoothGATTUnregisterEvent");
extern char bluetoothapis_export_anchor_14 __asm__("BluetoothGetRadioInfo");
extern char bluetoothapis_export_anchor_15 __asm__("BluetoothRegisterForAuthenticationEx");
extern char bluetoothapis_export_anchor_16 __asm__("BluetoothSdpEnumAttributes");
extern char bluetoothapis_export_anchor_17 __asm__("BluetoothSdpGetAttributeValue");
extern char bluetoothapis_export_anchor_18 __asm__("BluetoothSdpGetContainerElementData");
extern char bluetoothapis_export_anchor_19 __asm__("BluetoothSdpGetElementData");
extern char bluetoothapis_export_anchor_20 __asm__("BluetoothUnregisterAuthentication");
extern char bluetoothapis_export_anchor_21 __asm__("DllCanUnloadNow");
__attribute__((used)) static const void *const bluetoothapis_export_anchors[] = {
    &bluetoothapis_export_anchor_0,
    &bluetoothapis_export_anchor_1,
    &bluetoothapis_export_anchor_2,
    &bluetoothapis_export_anchor_3,
    &bluetoothapis_export_anchor_4,
    &bluetoothapis_export_anchor_5,
    &bluetoothapis_export_anchor_6,
    &bluetoothapis_export_anchor_7,
    &bluetoothapis_export_anchor_8,
    &bluetoothapis_export_anchor_9,
    &bluetoothapis_export_anchor_10,
    &bluetoothapis_export_anchor_11,
    &bluetoothapis_export_anchor_12,
    &bluetoothapis_export_anchor_13,
    &bluetoothapis_export_anchor_14,
    &bluetoothapis_export_anchor_15,
    &bluetoothapis_export_anchor_16,
    &bluetoothapis_export_anchor_17,
    &bluetoothapis_export_anchor_18,
    &bluetoothapis_export_anchor_19,
    &bluetoothapis_export_anchor_20,
    &bluetoothapis_export_anchor_21,
    0,
};
#endif
