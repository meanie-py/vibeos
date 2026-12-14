/* bthprops is Rust (sdk/lib/rust/bthprops-rust); a CMake target needs one TU. */
typedef int bthprops_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char bthprops_export_anchor_0 __asm__("_BluetoothEnableDiscovery@8");
extern char bthprops_export_anchor_1 __asm__("_BluetoothEnableIncomingConnections@8");
extern char bthprops_export_anchor_2 __asm__("_BluetoothIsConnectable@4");
extern char bthprops_export_anchor_3 __asm__("_BluetoothIsDiscoverable@4");
extern char bthprops_export_anchor_4 __asm__("_DllCanUnloadNow@0");
__attribute__((used)) static const void *const bthprops_export_anchors[] = {
    &bthprops_export_anchor_0,
    &bthprops_export_anchor_1,
    &bthprops_export_anchor_2,
    &bthprops_export_anchor_3,
    &bthprops_export_anchor_4,
    0,
};
#elif defined(__x86_64__)
extern char bthprops_export_anchor_0 __asm__("BluetoothEnableDiscovery");
extern char bthprops_export_anchor_1 __asm__("BluetoothEnableIncomingConnections");
extern char bthprops_export_anchor_2 __asm__("BluetoothIsConnectable");
extern char bthprops_export_anchor_3 __asm__("BluetoothIsDiscoverable");
extern char bthprops_export_anchor_4 __asm__("DllCanUnloadNow");
__attribute__((used)) static const void *const bthprops_export_anchors[] = {
    &bthprops_export_anchor_0,
    &bthprops_export_anchor_1,
    &bthprops_export_anchor_2,
    &bthprops_export_anchor_3,
    &bthprops_export_anchor_4,
    0,
};
#elif defined(__aarch64__)
extern char bthprops_export_anchor_0 __asm__("BluetoothEnableDiscovery");
extern char bthprops_export_anchor_1 __asm__("BluetoothEnableIncomingConnections");
extern char bthprops_export_anchor_2 __asm__("BluetoothIsConnectable");
extern char bthprops_export_anchor_3 __asm__("BluetoothIsDiscoverable");
extern char bthprops_export_anchor_4 __asm__("DllCanUnloadNow");
__attribute__((used)) static const void *const bthprops_export_anchors[] = {
    &bthprops_export_anchor_0,
    &bthprops_export_anchor_1,
    &bthprops_export_anchor_2,
    &bthprops_export_anchor_3,
    &bthprops_export_anchor_4,
    0,
};
#endif
