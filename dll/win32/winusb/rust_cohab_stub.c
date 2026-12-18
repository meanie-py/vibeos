/* winusb is Rust (sdk/lib/rust/winusb-rust); a CMake target needs one TU. */
typedef int winusb_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char winusb_export_anchor_0 __asm__("_WinUsb_AbortPipe@8");
extern char winusb_export_anchor_1 __asm__("_WinUsb_ControlTransfer@28");
extern char winusb_export_anchor_2 __asm__("_WinUsb_FlushPipe@8");
extern char winusb_export_anchor_3 __asm__("_WinUsb_Free@4");
extern char winusb_export_anchor_4 __asm__("_WinUsb_GetAssociatedInterface@12");
extern char winusb_export_anchor_5 __asm__("_WinUsb_GetCurrentAlternateSetting@8");
extern char winusb_export_anchor_6 __asm__("_WinUsb_GetDescriptor@28");
extern char winusb_export_anchor_7 __asm__("_WinUsb_GetOverlappedResult@16");
extern char winusb_export_anchor_8 __asm__("_WinUsb_GetPipePolicy@20");
extern char winusb_export_anchor_9 __asm__("_WinUsb_GetPowerPolicy@16");
extern char winusb_export_anchor_10 __asm__("_WinUsb_Initialize@8");
extern char winusb_export_anchor_11 __asm__("_WinUsb_QueryDeviceInformation@16");
extern char winusb_export_anchor_12 __asm__("_WinUsb_QueryInterfaceSettings@12");
extern char winusb_export_anchor_13 __asm__("_WinUsb_QueryPipe@16");
extern char winusb_export_anchor_14 __asm__("_WinUsb_ReadPipe@24");
extern char winusb_export_anchor_15 __asm__("_WinUsb_ResetPipe@8");
extern char winusb_export_anchor_16 __asm__("_WinUsb_SetCurrentAlternateSetting@8");
extern char winusb_export_anchor_17 __asm__("_WinUsb_SetPipePolicy@20");
extern char winusb_export_anchor_18 __asm__("_WinUsb_SetPowerPolicy@16");
extern char winusb_export_anchor_19 __asm__("_WinUsb_WritePipe@24");
__attribute__((used)) static const void *const winusb_export_anchors[] = {
    &winusb_export_anchor_0,
    &winusb_export_anchor_1,
    &winusb_export_anchor_2,
    &winusb_export_anchor_3,
    &winusb_export_anchor_4,
    &winusb_export_anchor_5,
    &winusb_export_anchor_6,
    &winusb_export_anchor_7,
    &winusb_export_anchor_8,
    &winusb_export_anchor_9,
    &winusb_export_anchor_10,
    &winusb_export_anchor_11,
    &winusb_export_anchor_12,
    &winusb_export_anchor_13,
    &winusb_export_anchor_14,
    &winusb_export_anchor_15,
    &winusb_export_anchor_16,
    &winusb_export_anchor_17,
    &winusb_export_anchor_18,
    &winusb_export_anchor_19,
    0,
};
#elif defined(__x86_64__)
extern char winusb_export_anchor_0 __asm__("WinUsb_AbortPipe");
extern char winusb_export_anchor_1 __asm__("WinUsb_ControlTransfer");
extern char winusb_export_anchor_2 __asm__("WinUsb_FlushPipe");
extern char winusb_export_anchor_3 __asm__("WinUsb_Free");
extern char winusb_export_anchor_4 __asm__("WinUsb_GetAssociatedInterface");
extern char winusb_export_anchor_5 __asm__("WinUsb_GetCurrentAlternateSetting");
extern char winusb_export_anchor_6 __asm__("WinUsb_GetDescriptor");
extern char winusb_export_anchor_7 __asm__("WinUsb_GetOverlappedResult");
extern char winusb_export_anchor_8 __asm__("WinUsb_GetPipePolicy");
extern char winusb_export_anchor_9 __asm__("WinUsb_GetPowerPolicy");
extern char winusb_export_anchor_10 __asm__("WinUsb_Initialize");
extern char winusb_export_anchor_11 __asm__("WinUsb_QueryDeviceInformation");
extern char winusb_export_anchor_12 __asm__("WinUsb_QueryInterfaceSettings");
extern char winusb_export_anchor_13 __asm__("WinUsb_QueryPipe");
extern char winusb_export_anchor_14 __asm__("WinUsb_ReadPipe");
extern char winusb_export_anchor_15 __asm__("WinUsb_ResetPipe");
extern char winusb_export_anchor_16 __asm__("WinUsb_SetCurrentAlternateSetting");
extern char winusb_export_anchor_17 __asm__("WinUsb_SetPipePolicy");
extern char winusb_export_anchor_18 __asm__("WinUsb_SetPowerPolicy");
extern char winusb_export_anchor_19 __asm__("WinUsb_WritePipe");
__attribute__((used)) static const void *const winusb_export_anchors[] = {
    &winusb_export_anchor_0,
    &winusb_export_anchor_1,
    &winusb_export_anchor_2,
    &winusb_export_anchor_3,
    &winusb_export_anchor_4,
    &winusb_export_anchor_5,
    &winusb_export_anchor_6,
    &winusb_export_anchor_7,
    &winusb_export_anchor_8,
    &winusb_export_anchor_9,
    &winusb_export_anchor_10,
    &winusb_export_anchor_11,
    &winusb_export_anchor_12,
    &winusb_export_anchor_13,
    &winusb_export_anchor_14,
    &winusb_export_anchor_15,
    &winusb_export_anchor_16,
    &winusb_export_anchor_17,
    &winusb_export_anchor_18,
    &winusb_export_anchor_19,
    0,
};
#elif defined(__aarch64__)
extern char winusb_export_anchor_0 __asm__("WinUsb_AbortPipe");
extern char winusb_export_anchor_1 __asm__("WinUsb_ControlTransfer");
extern char winusb_export_anchor_2 __asm__("WinUsb_FlushPipe");
extern char winusb_export_anchor_3 __asm__("WinUsb_Free");
extern char winusb_export_anchor_4 __asm__("WinUsb_GetAssociatedInterface");
extern char winusb_export_anchor_5 __asm__("WinUsb_GetCurrentAlternateSetting");
extern char winusb_export_anchor_6 __asm__("WinUsb_GetDescriptor");
extern char winusb_export_anchor_7 __asm__("WinUsb_GetOverlappedResult");
extern char winusb_export_anchor_8 __asm__("WinUsb_GetPipePolicy");
extern char winusb_export_anchor_9 __asm__("WinUsb_GetPowerPolicy");
extern char winusb_export_anchor_10 __asm__("WinUsb_Initialize");
extern char winusb_export_anchor_11 __asm__("WinUsb_QueryDeviceInformation");
extern char winusb_export_anchor_12 __asm__("WinUsb_QueryInterfaceSettings");
extern char winusb_export_anchor_13 __asm__("WinUsb_QueryPipe");
extern char winusb_export_anchor_14 __asm__("WinUsb_ReadPipe");
extern char winusb_export_anchor_15 __asm__("WinUsb_ResetPipe");
extern char winusb_export_anchor_16 __asm__("WinUsb_SetCurrentAlternateSetting");
extern char winusb_export_anchor_17 __asm__("WinUsb_SetPipePolicy");
extern char winusb_export_anchor_18 __asm__("WinUsb_SetPowerPolicy");
extern char winusb_export_anchor_19 __asm__("WinUsb_WritePipe");
__attribute__((used)) static const void *const winusb_export_anchors[] = {
    &winusb_export_anchor_0,
    &winusb_export_anchor_1,
    &winusb_export_anchor_2,
    &winusb_export_anchor_3,
    &winusb_export_anchor_4,
    &winusb_export_anchor_5,
    &winusb_export_anchor_6,
    &winusb_export_anchor_7,
    &winusb_export_anchor_8,
    &winusb_export_anchor_9,
    &winusb_export_anchor_10,
    &winusb_export_anchor_11,
    &winusb_export_anchor_12,
    &winusb_export_anchor_13,
    &winusb_export_anchor_14,
    &winusb_export_anchor_15,
    &winusb_export_anchor_16,
    &winusb_export_anchor_17,
    &winusb_export_anchor_18,
    &winusb_export_anchor_19,
    0,
};
#endif
